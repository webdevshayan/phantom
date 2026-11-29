/*
 * Wire parity gate. The golden byte arrays here mirror the Rust tests
 * in src-tauri/src/ipc/tests.rs; both suites must pass for the same
 * frames, or the render layer and the core have drifted.
 */
"use strict";

const assert = require("assert");
const codec = require("./codec.js");

function frame(array) {
  return new Uint8Array(array);
}

const SPACES_GOLDEN = frame([
  1, 0, 0, 0, // variant: Spaces
  1, 0, 0, 0, 0, 0, 0, 0, // one space
  1, 0, 0, 0, 0, 0, 0, 0, // id 1
  4, 0, 0, 0, 0, 0, 0, 0, 87, 111, 114, 107, // "Work"
  1, 0, 0, 0, 0, 0, 0, 0, // one tab
  2, 0, 0, 0, 0, 0, 0, 0, // tab id 2
  13, 0, 0, 0, 0, 0, 0, 0, 104, 116, 116, 112, 115, 58, 47, 47, 120, 46, 100,
  101, 118, // "https://x.dev"
  1, 0, 0, 0, 0, 0, 0, 0, 88, // "X"
  1, 0, 0, 0, // tabCount 1
  1, // active
]);

const SAVE_DRAFT_GOLDEN = frame([
  13, 0, 0, 0, // variant: SaveFormDraft
  3, 0, 0, 0, 0, 0, 0, 0, // key.space 3
  13, 0, 0, 0, 0, 0, 0, 0, 104, 116, 116, 112, 115, 58, 47, 47, 120, 46, 100,
  101, 118, // key.origin "https://x.dev"
  7, 0, 0, 0, 0, 0, 0, 0, 99, 111, 109, 112, 111, 115, 101, // key.form "compose"
  1, 0, 0, 0, 0, 0, 0, 0, // one field
  1, 0, 0, 0, 0, 0, 0, 0, 97, // "a"
  1, 0, 0, 0, 0, 0, 0, 0, 49, // "1"
]);

const DRAFT_SOME_GOLDEN = frame([
  3, 0, 0, 0, // variant: Draft
  1, // option: some
  1, 0, 0, 0, 0, 0, 0, 0, // one field
  1, 0, 0, 0, 0, 0, 0, 0, 107, // "k"
  1, 0, 0, 0, 0, 0, 0, 0, 118, // "v"
  9, 0, 0, 0, 0, 0, 0, 0, // updatedAt 9
]);

const FLAGS_GOLDEN = frame([
  2, 0, 0, 0, // variant: Flags
  1, 0, 0, 0, 0, 0, 0, 0, // one flag
  0, // key 0
  10, 0, 0, 0, 0, 0, 0, 0, 83, 112, 108, 105, 116, 32, 118, 105, 101, 119, // "Split view"
  28, 0, 0, 0, 0, 0, 0, 0,
  79, 112, 101, 110, 32, 116, 119, 111, 32, 112, 97, 110, 101, 108, 115, 32,
  115, 105, 100, 101, 32, 98, 121, 32, 115, 105, 100, 101, // "Open two panels side by side"
  1, // enabled
  0, // overridden
]);

let passed = 0;
function check(name, fn) {
  fn();
  passed += 1;
  console.log("ok", name);
}

check("list spaces is exactly four bytes", () => {
  assert.deepStrictEqual(Array.from(codec.encodeRequest({ kind: 1 })), [1, 0, 0, 0]);
});

check("get theme dark is variant plus one byte", () => {
  assert.deepStrictEqual(Array.from(codec.encodeRequest({ kind: 0, dark: true })), [0, 0, 0, 0, 1]);
});

check("set flag is variant, key byte, bool byte", () => {
  assert.deepStrictEqual(
    Array.from(codec.encodeRequest({ kind: 11, key: 1, value: false })),
    [11, 0, 0, 0, 1, 0]
  );
});

check("create space matches the rust golden", () => {
  assert.deepStrictEqual(
    Array.from(codec.encodeRequest({ kind: 2, name: "Work" })),
    [2, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 87, 111, 114, 107]
  );
});

check("save form draft matches the rust layout", () => {
  const out = codec.encodeRequest({
    kind: 13,
    key: { space: 3, origin: "https://x.dev", form: "compose" },
    fields: [["a", "1"]],
  });
  assert.deepStrictEqual(Array.from(out), Array.from(SAVE_DRAFT_GOLDEN));
});

check("clear drafts encodes the none option", () => {
  assert.deepStrictEqual(
    Array.from(codec.encodeRequest({ kind: 15, space: null })),
    [15, 0, 0, 0, 0]
  );
  assert.deepStrictEqual(
    Array.from(codec.encodeRequest({ kind: 15, space: 4 })),
    [15, 0, 0, 0, 1, 4, 0, 0, 0, 0, 0, 0, 0]
  );
});

check("ok response decodes", () => {
  assert.deepStrictEqual(codec.decodeResponse(frame([7, 0, 0, 0])), { kind: 7 });
});

check("saved response decodes", () => {
  assert.deepStrictEqual(codec.decodeResponse(frame([6, 0, 0, 0])), { kind: 6 });
});

check("rejected response carries the core message", () => {
  const res = codec.decodeResponse(frame([8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 120]));
  assert.deepStrictEqual(res, { kind: 8, message: "x" });
});

check("spaces golden decodes to the flat view", () => {
  const res = codec.decodeResponse(SPACES_GOLDEN);
  assert.deepStrictEqual(res, {
    kind: 1,
    spaces: [
      {
        id: 1,
        name: "Work",
        tabs: [{ id: 2, url: "https://x.dev", title: "X" }],
        tabCount: 1,
        active: true,
      },
    ],
  });
});

check("flags golden decodes", () => {
  const res = codec.decodeResponse(FLAGS_GOLDEN);
  assert.deepStrictEqual(res, {
    kind: 2,
    flags: [
      {
        key: 0,
        label: "Split view",
        description: "Open two panels side by side",
        enabled: true,
        overridden: false,
      },
    ],
  });
});

check("draft option none decodes", () => {
  assert.deepStrictEqual(codec.decodeResponse(frame([3, 0, 0, 0, 0])), {
    kind: 3,
    draft: null,
  });
});

check("draft option some decodes", () => {
  const res = codec.decodeResponse(DRAFT_SOME_GOLDEN);
  assert.deepStrictEqual(res, {
    kind: 3,
    draft: { fields: [["k", "v"]], updatedAt: 9 },
  });
});

check("unknown response kinds throw", () => {
  assert.throws(() => codec.decodeResponse(frame([99, 0, 0, 0])));
});

check("unknown request kinds throw", () => {
  assert.throws(() => codec.encodeRequest({ kind: 99 }));
});

/* --- rejection contract: the reader is as defensive as the core ----- */

check("a truncated string frame throws instead of desyncing", () => {
  // Theme variant, then a claimed length of 5 with only 3 bytes behind it
  const truncated = frame([0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 97, 98, 99]);
  assert.throws(() => codec.decodeResponse(truncated));
});

check("a u64 read past the end throws", () => {
  // Spaces variant needs a count; only three bytes remain
  assert.throws(() => codec.decodeResponse(frame([1, 0, 0, 0, 1, 0, 0])));
});

check("a vector length beyond the remaining frame throws up front", () => {
  // Spaces variant claiming 4294967296 elements inside a 16-byte frame;
  // the count must be refused before a single element read runs
  const hostile = frame([
    1, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0,
  ]);
  assert.throws(() => codec.decodeResponse(hostile));
});

check("a frame over the wire budget throws before decode", () => {
  const oversized = new Uint8Array(256 * 1024 + 1);
  oversized[0] = 7; // a valid Ok variant, if size did not matter
  assert.throws(() => codec.decodeResponse(oversized));
});

check("a zero-length string at the frame edge still decodes", () => {
  // Guard rail: the rejection rules must not punish well-formed frames
  assert.deepStrictEqual(
    codec.decodeResponse(frame([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])),
    { kind: 0, theme: "" }
  );
});

/* --- carrier: the android bridge wraps frames in one base64 string --- */

check("the base64 carrier of one frame is exact", () => {
  // Mirrors the rust-side constant in src-tauri/src/ipc/tests.rs.
  assert.strictEqual(codec.toBase64(frame([1, 0, 0, 0])), "AQAAAA==");
});

check("the carrier unwraps back to every golden frame", () => {
  for (const golden of [SPACES_GOLDEN, SAVE_DRAFT_GOLDEN, DRAFT_SOME_GOLDEN, FLAGS_GOLDEN]) {
    const bin = atob(codec.toBase64(golden));
    const back = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i += 1) back[i] = bin.charCodeAt(i);
    assert.deepStrictEqual(Array.from(back), Array.from(golden));
  }
});

check("an empty frame carries as an empty string", () => {
  assert.strictEqual(codec.toBase64(frame([])), "");
});

console.log(passed + " parity checks passed");
