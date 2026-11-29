/*
 * Phantom render codec: the exact bincode subset the core speaks.
 * Little-endian, fixed-width integers, u64 length prefixes for strings
 * and vectors, u32 variant indices for enums, u8 for booleans and
 * option tags. Variant indices are a contract shared with
 * src-tauri/src/ipc/mod.rs; never reorder either side.
 *
 * The reader is as defensive as the core: the 256 KiB budget applies
 * before any decode, every read is bounded to the frame, and length
 * prefixes can never drive a loop beyond the bytes that exist.
 */
(function (root, factory) {
  "use strict";
  const api = factory();
  if (typeof module === "object" && module.exports) {
    module.exports = api;
  }
  if (root) {
    root.PhantomCodec = api;
  }
})(typeof globalThis !== "undefined" ? globalThis : this, function () {
  "use strict";

  const REQUEST_KINDS = {
    GetTheme: 0,
    ListSpaces: 1,
    CreateSpace: 2,
    RenameSpace: 3,
    DeleteSpace: 4,
    OpenTab: 5,
    CloseTab: 6,
    ActivateSpace: 7,
    ActivateTab: 8,
    SaveSession: 9,
    ListFlags: 10,
    SetFlag: 11,
    ResetFlag: 12,
    SaveFormDraft: 13,
    LoadFormDraft: 14,
    ClearFormDrafts: 15,
    DraftSummaries: 16,
  };

  const RESPONSE_KINDS = {
    Theme: 0,
    Spaces: 1,
    Flags: 2,
    Draft: 3,
    DraftSummaries: 4,
    DraftsCleared: 5,
    Saved: 6,
    Ok: 7,
    Rejected: 8,
  };

  // The core refuses frames over this budget before decoding; this
  // side enforces the same rule, so both directions share one limit.
  const MAX_FRAME_BYTES = 256 * 1024;

  class Writer {
    constructor() {
      this.bytes = [];
    }
    u8(v) {
      this.bytes.push(v & 0xff);
      return this;
    }
    bool(v) {
      return this.u8(v ? 1 : 0);
    }
    u32(v) {
      this.bytes.push(v & 0xff, (v >>> 8) & 0xff, (v >>> 16) & 0xff, (v >>> 24) & 0xff);
      return this;
    }
    u64(v) {
      const lo = v % 4294967296;
      const hi = Math.floor(v / 4294967296);
      return this.u32(lo).u32(hi);
    }
    string(s) {
      const encoded = new TextEncoder().encode(s);
      this.u64(encoded.length);
      for (let i = 0; i < encoded.length; i += 1) {
        this.bytes.push(encoded[i]);
      }
      return this;
    }
    finish() {
      return new Uint8Array(this.bytes);
    }
  }

  class Reader {
    constructor(bytes) {
      this.bytes = bytes;
      this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
      this.pos = 0;
    }

    /* A frame that ends early is corrupt or hostile; refuse it before
     * any read can run past the bytes that actually exist. */
    need(n) {
      if (this.pos + n > this.bytes.byteLength) {
        throw new Error("frame ends early: wanted " + n + " bytes at " + this.pos);
      }
    }

    u8() {
      this.need(1);
      const v = this.view.getUint8(this.pos);
      this.pos += 1;
      return v;
    }
    bool() {
      return this.u8() === 1;
    }
    u32() {
      this.need(4);
      const v = this.view.getUint32(this.pos, true);
      this.pos += 4;
      return v;
    }
    u64() {
      this.need(8);
      const lo = this.view.getUint32(this.pos, true);
      const hi = this.view.getUint32(this.pos + 4, true);
      this.pos += 8;
      return hi * 4294967296 + lo;
    }
    string() {
      const len = Number(this.u64());
      this.need(len);
      const text = new TextDecoder().decode(this.bytes.subarray(this.pos, this.pos + len));
      this.pos += len;
      return text;
    }
    vec(read) {
      const n = Number(this.u64());
      // Every real element costs at least one byte, so a count beyond
      // the remaining frame can only be corrupt or hostile. Refuse it
      // up front; a wire-controlled length never drives the loop.
      if (n > this.bytes.byteLength - this.pos) {
        throw new Error("vector length " + n + " exceeds the frame");
      }
      const out = [];
      for (let i = 0; i < n; i += 1) {
        out.push(read(this));
      }
      return out;
    }
    option(read) {
      const tag = this.u8();
      return tag === 0 ? null : read(this);
    }
  }

  function readTab(r) {
    return { id: r.u64(), url: r.string(), title: r.string() };
  }

  function readSpace(r) {
    return {
      id: r.u64(),
      name: r.string(),
      tabs: r.vec(readTab),
      tabCount: r.u32(),
      active: r.bool(),
    };
  }

  function readFlag(r) {
    return {
      key: r.u8(),
      label: r.string(),
      description: r.string(),
      enabled: r.bool(),
      overridden: r.bool(),
    };
  }

  function readDraft(r) {
    const fields = r.vec((r2) => [r2.string(), r2.string()]);
    return { fields, updatedAt: r.u64() };
  }

  function readSummary(r) {
    return { origin: r.string(), drafts: r.u32(), updatedAt: r.u64() };
  }

  function encodeRequest(req) {
    const w = new Writer();
    w.u32(req.kind);
    switch (req.kind) {
      case 0:
        w.bool(req.dark === true);
        break;
      case 1:
      case 9:
      case 10:
      case 16:
        break;
      case 2:
        w.string(req.name);
        break;
      case 3:
        w.u64(req.id);
        w.string(req.name);
        break;
      case 4:
        w.u64(req.id);
        break;
      case 5:
        w.u64(req.space);
        w.string(req.url);
        break;
      case 6:
        w.u64(req.space);
        w.u64(req.tab);
        break;
      case 7:
        w.u64(req.id);
        break;
      case 8:
        w.u64(req.space);
        w.u64(req.tab);
        break;
      case 11:
        w.u8(req.key);
        w.bool(req.value === true);
        break;
      case 12:
        w.u8(req.key);
        break;
      case 13:
        w.u64(req.key.space);
        w.string(req.key.origin);
        w.string(req.key.form);
        w.u64(req.fields.length);
        for (const [name, value] of req.fields) {
          w.string(name);
          w.string(value);
        }
        break;
      case 14:
        w.u64(req.key.space);
        w.string(req.key.origin);
        w.string(req.key.form);
        break;
      case 15:
        if (req.space === null || req.space === undefined) {
          w.u8(0);
        } else {
          w.u8(1);
          w.u64(req.space);
        }
        break;
      default:
        throw new Error("unknown request kind " + req.kind);
    }
    return w.finish();
  }

  /* The android bridge carries strings only, so frames ride to the
   * core base64-wrapped there. Chunked conversion keeps the call
   * stack flat for large frames. */
  function toBase64(bytes) {
    let binary = "";
    for (let i = 0; i < bytes.length; i += 0x8000) {
      binary += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
    }
    return btoa(binary);
  }

  function decodeResponse(bytes) {
    if (bytes.byteLength > MAX_FRAME_BYTES) {
      throw new Error("frame exceeds the " + MAX_FRAME_BYTES + " byte budget");
    }
    const r = new Reader(bytes);
    const kind = r.u32();
    switch (kind) {
      case 0:
        return { kind, theme: r.string() };
      case 1:
        return { kind, spaces: r.vec(readSpace) };
      case 2:
        return { kind, flags: r.vec(readFlag) };
      case 3:
        return { kind, draft: r.option(readDraft) };
      case 4:
        return { kind, summaries: r.vec(readSummary) };
      case 5:
        return { kind, cleared: r.u32() };
      case 6:
        return { kind };
      case 7:
        return { kind };
      case 8:
        return { kind, message: r.string() };
      default:
        throw new Error("unknown response kind " + kind);
    }
  }

  return {
    Writer,
    Reader,
    encodeRequest,
    decodeResponse,
    toBase64,
    REQUEST_KINDS,
    RESPONSE_KINDS,
  };
});
