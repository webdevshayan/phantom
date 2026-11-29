/*
 * Render layer. This file paints decoded frames and forwards gestures
 * as requests; it holds no rules. Every validation, limit and decision
 * lives in the Rust core — a Rejected frame is painted verbatim.
 */
"use strict";

(function () {
  const codec = window.PhantomCodec;
  const view = { spaces: [], flags: [], summaries: [] };

  /* Android's ipc bridge carries strings only: a raw octet-stream
   * body cannot reach the core there, so on android the same bincode
   * frame rides in one base64 string (docs/wire.md, carrier).
   * Desktop webviews keep the raw body. */
  const ANDROID = /android/i.test(navigator.userAgent);

  function $(id) {
    return document.getElementById(id);
  }

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function setState(node, state) {
    node.dataset.state = state;
  }

  function describe(error) {
    if (error && error.message) return error.message;
    return String(error);
  }

  /* --- transport -------------------------------------------------------- */

  /* One dispatch at a time. The wire carries no sequence number, so
   * concurrent actions could land out of order and paint stale state
   * over fresh frames, and a rejection could be attributed to whichever
   * action was remembered last. The queue keeps responses in request
   * order and every error with its own action. */
  let inflight = Promise.resolve();

  function act(request, label) {
    const run = () =>
      send(request).then(
        (response) => {
          apply(response);
          return response;
        },
        (error) => {
          toast(describe(error), "error");
          return null;
        }
      );
    const turn = inflight.then(run, run);
    // Keep the queue alive whichever way this turn lands.
    inflight = turn.then(
      () => undefined,
      () => undefined
    );
    return turn.finally(() => {
      if (label === "reload") {
        setState($("reload-btn"), "default");
      }
    });
  }

  /* --- paint ------------------------------------------------------------ */

  async function send(request) {
    if (!window.__TAURI__ || !window.__TAURI__.core) {
      throw new Error("the shell is not running; build with --features shell");
    }
    const frame = codec.encodeRequest(request);
    const payload = ANDROID ? codec.toBase64(frame) : frame;
    const raw = await window.__TAURI__.core.invoke("dispatch", payload);
    return codec.decodeResponse(new Uint8Array(raw));
  }

  function toast(message, tone) {
    const node = $("toast");
    node.textContent = message;
    node.dataset.tone = tone || "error";
    node.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(() => {
      node.hidden = true;
    }, 2600);
  }

  function injectTokens(css) {
    let style = document.getElementById("phantom-tokens");
    if (!style) {
      style = el("style");
      style.id = "phantom-tokens";
      document.head.appendChild(style);
    }
    style.textContent = ":root{" + css + "}";
  }

  function renderSpaces() {
    const rail = $("space-rail");
    rail.replaceChildren();
    for (const space of view.spaces) {
      const pill = el("button", "space-pill");
      pill.type = "button";
      pill.setAttribute("role", "tab");
      pill.setAttribute("aria-selected", space.active ? "true" : "false");
      setState(pill, "default");
      pill.appendChild(el("span", "space-dot"));
      pill.appendChild(el("span", "space-name", space.name));
      pill.appendChild(el("span", "space-count", String(space.tabCount)));
      pill.addEventListener("click", () => {
        // The crossfade is the one effect the whole design leans on:
        // it must mean success, so a rejected switch never animates.
        act({ kind: 7, id: space.id }, "switch space").then((res) => {
          if (res) swapChips();
        });
      });
      rail.appendChild(pill);
    }
    renderTabs();
  }

  function renderTabs() {
    const chips = $("tab-chips");
    chips.replaceChildren();
    const active = view.spaces.find((s) => s.active);
    if (!active) return;
    for (const tab of active.tabs) {
      const chip = el("div", "chip");
      chip.setAttribute("role", "listitem");
      setState(chip, "default");
      const label = el("button", "chip-label", tab.title);
      label.type = "button";
      label.title = tab.url;
      label.setAttribute("aria-label", tab.title + ", " + tab.url);
      label.addEventListener("click", () => {
        act({ kind: 8, space: active.id, tab: tab.id }, "activate tab");
      });
      const close = el("button", "chip-close", "\u00d7");
      close.type = "button";
      setState(close, "default");
      close.setAttribute("aria-label", "Close " + tab.title);
      close.addEventListener("click", () => {
        act({ kind: 6, space: active.id, tab: tab.id }, "close tab");
      });
      chip.appendChild(label);
      chip.appendChild(close);
      chips.appendChild(chip);
    }
  }

  function swapChips() {
    const chips = $("tab-chips");
    chips.classList.remove("swap");
    void chips.offsetWidth;
    chips.classList.add("swap");
  }

  function renderFlags() {
    const panel = $("panel");
    if (panel.dataset.view !== "flags") return;
    const list = $("panel-list");
    list.replaceChildren();
    if (view.flags.length === 0) {
      list.appendChild(el("p", "panel-empty", "No flags are declared."));
      return;
    }
    for (const flag of view.flags) {
      const row = el("div", "flag-row");
      const text = el("div", "flag-text");
      text.appendChild(el("div", "flag-label", flag.label));
      text.appendChild(el("div", "flag-desc", flag.description));
      const sw = el("button", "switch");
      sw.type = "button";
      setState(sw, flag.enabled ? "on" : "off");
      sw.setAttribute("role", "switch");
      sw.setAttribute("aria-checked", String(flag.enabled));
      sw.setAttribute("aria-label", flag.label);
      sw.addEventListener("click", () => {
        act({ kind: 11, key: flag.key, value: !flag.enabled }, "set flag");
      });
      row.appendChild(text);
      row.appendChild(sw);
      list.appendChild(row);
    }
  }

  function renderSummaries() {
    const panel = $("panel");
    if (panel.dataset.view !== "drafts") return;
    const list = $("panel-list");
    list.replaceChildren();
    if (view.summaries.length === 0) {
      list.appendChild(el("p", "panel-empty", "No drafts are stored."));
      return;
    }
    for (const summary of view.summaries) {
      const row = el("div", "origin-row");
      const text = el("div", "origin-text");
      text.appendChild(el("div", "origin-name", summary.origin));
      const when = new Date(summary.updatedAt * 1000).toLocaleString();
      text.appendChild(el("div", "origin-meta", summary.drafts + " drafts, last " + when));
      row.appendChild(text);
      list.appendChild(row);
    }
  }

  function apply(response) {
    switch (response.kind) {
      case 0:
        injectTokens(response.theme);
        break;
      case 1:
        view.spaces = response.spaces;
        renderSpaces();
        break;
      case 2:
        view.flags = response.flags;
        renderFlags();
        break;
      case 3:
        view.draft = response.draft;
        break;
      case 4:
        view.summaries = response.summaries;
        renderSummaries();
        break;
      case 5:
        toast("Cleared " + response.cleared + " drafts", "success");
        act({ kind: 16 }, "refresh drafts");
        break;
      case 8:
        toast(response.message, "error");
        break;
      default:
        break;
    }
  }

  /* --- menu and panel ---------------------------------------------------- */

  const MENU = [
    {
      label: "New space",
      run: () => act({ kind: 2, name: "Space " + (view.spaces.length + 1) }, "new space"),
    },
    {
      label: "New tab",
      run: () => $("omnibox-input").focus(),
    },
    {
      label: "Form drafts",
      run: () => {
        openPanel("drafts");
        act({ kind: 16 }, "refresh drafts");
      },
    },
    {
      label: "Feature flags",
      run: () => {
        openPanel("flags");
        act({ kind: 10 }, "refresh flags");
      },
    },
    {
      label: "Clear all drafts",
      run: () => act({ kind: 15, space: null }, "clear drafts"),
    },
    {
      label: "Save session",
      run: () => act({ kind: 9 }, "save session").then((res) => {
        if (res && res.kind === 6) toast("Session saved", "success");
      }),
    },
  ];

  function renderMenu() {
    const sheet = $("menu-sheet");
    sheet.replaceChildren();
    for (const item of MENU) {
      const button = el("button", "menu-item", item.label);
      button.type = "button";
      button.setAttribute("role", "menuitem");
      setState(button, "default");
      button.addEventListener("click", () => {
        closeMenu();
        item.run();
      });
      sheet.appendChild(button);
    }
  }

  function openMenu() {
    const sheet = $("menu-sheet");
    sheet.hidden = false;
    sheet.setAttribute("aria-hidden", "false");
    $("menu-btn").setAttribute("aria-expanded", "true");
  }

  function closeMenu() {
    const sheet = $("menu-sheet");
    sheet.hidden = true;
    sheet.setAttribute("aria-hidden", "true");
    $("menu-btn").setAttribute("aria-expanded", "false");
  }

  /* The sheet is a modal: while it is open it owns the keyboard, and
   * closing hands focus back to whoever opened it. */
  let panelInvoker = null;

  function openPanel(name) {
    const panel = $("panel");
    panelInvoker = document.activeElement;
    panel.dataset.view = name;
    panel.replaceChildren();
    panel.appendChild(
      el("h2", "panel-title", name === "flags" ? "Feature flags" : "Form drafts")
    );
    const close = el("button", "icon-btn panel-close", "\u00d7");
    close.type = "button";
    close.setAttribute("aria-label", "Close the panel");
    setState(close, "default");
    close.addEventListener("click", closePanel);
    panel.appendChild(close);
    const list = el("div", "panel-list");
    list.id = "panel-list";
    // Paint the sheet before the frames land: an empty body under the
    // title reads as a broken panel, not a loading one.
    list.appendChild(
      el("p", "panel-empty", name === "flags" ? "Loading flags…" : "Loading drafts…")
    );
    panel.appendChild(list);
    panel.hidden = false;
    panel.setAttribute("aria-hidden", "false");
    close.focus();
  }

  function closePanel() {
    const panel = $("panel");
    panel.hidden = true;
    panel.setAttribute("aria-hidden", "true");
    panel.dataset.view = "";
    if (panelInvoker && panelInvoker.isConnected) {
      panelInvoker.focus();
    }
    panelInvoker = null;
  }

  /* Cycle Tab inside the open sheet: keyboard focus must never land
   * on the controls hidden underneath the overlay. */
  function trapFocus(event, panel) {
    const stops = panel.querySelectorAll("button, [href], input, select, textarea");
    if (stops.length === 0) {
      event.preventDefault();
      return;
    }
    const first = stops[0];
    const last = stops[stops.length - 1];
    if (!panel.contains(document.activeElement)) {
      event.preventDefault();
      first.focus();
    } else if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }

  /* --- boot -------------------------------------------------------------- */

  function wireChrome() {
    $("omnibox").addEventListener("submit", async (event) => {
      event.preventDefault();
      const box = $("omnibox");
      const input = $("omnibox-input");
      const url = input.value.trim();
      if (!url) {
        setState(box, "error");
        toast("Type an http or https address");
        return;
      }
      const active = view.spaces.find((s) => s.active);
      if (!active) {
        toast("Create a space first");
        return;
      }
      setState(box, "loading");
      const res = await act({ kind: 5, space: active.id, url }, "open tab");
      // The omnibox owns its error state: it judges only its own
      // submit's outcome, never another action's rejection.
      if (!res || res.kind === 8) {
        setState(box, "error");
      } else {
        setState(box, "default");
      }
      input.value = "";
      input.focus();
    });

    $("omnibox-input").addEventListener("input", () => {
      const box = $("omnibox");
      if (box.dataset.state === "error") {
        setState(box, "default");
      }
    });

    $("reload-btn").addEventListener("click", () => {
      setState($("reload-btn"), "loading");
      act({ kind: 9 }, "reload").then((res) => {
        if (res && res.kind === 6) toast("Session saved", "success");
      });
    });

    $("menu-btn").addEventListener("click", () => {
      const open = $("menu-sheet").hidden;
      if (open) {
        openMenu();
      } else {
        closeMenu();
      }
    });

    document.addEventListener("click", (event) => {
      const sheet = $("menu-sheet");
      if (!sheet.hidden && !sheet.contains(event.target) && event.target.id !== "menu-btn") {
        closeMenu();
      }
    });

    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        closeMenu();
        closePanel();
        return;
      }
      const panel = $("panel");
      if (event.key === "Tab" && !panel.hidden) {
        trapFocus(event, panel);
      }
    });
  }

  async function boot() {
    $("app").hidden = false;
    wireChrome();
    renderMenu();
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    // The palette follows the OS for the whole session, not only the
    // boot snapshot: a dark/light flip mid-session re-requests tokens.
    media.addEventListener("change", (event) => {
      act({ kind: 0, dark: event.matches }, "theme");
    });
    // All three opening frames go out together; the dispatch queue
    // keeps their order stable, and the cold-start fallbacks in
    // tokens.css paint until the theme lands.
    await Promise.all([
      act({ kind: 0, dark: media.matches }, "theme"),
      act({ kind: 1 }, "spaces"),
      act({ kind: 10 }, "flags"),
    ]);
  }

  document.addEventListener("DOMContentLoaded", boot);
})();
