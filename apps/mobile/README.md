# Phantom mobile

The Phantom mobile browser, rebuilt on Tauri v2 with a Rust-only core.
All decisions — validation, limits, id allocation, isolation, eviction,
flags — live in Rust. The WebView is a pure render layer: it decodes
binary frames, paints tokens, and forwards gestures. There is no
business logic in the UI and no JSON on the wire.

## Layout

```
apps/mobile/
  src-tauri/
    src/
      theme/               the visual contract: tokens before widgets
      modules/
        spaces/            spaces, tabs, focus rules
        form_saving/       origin-scoped draft vault
        feature_flags/     typed flag registry
        state_restoration/ atomic, versioned snapshots
      ipc/                 bincode envelopes + golden frames
      shell/               the tauri binding (feature-gated)
    tauri.conf.json
    capabilities/
  ui/                      render layer: codec + chrome markup + styles
  docs/wire.md             the wire contract
```

## Build gates

Pure core (no system webview deps needed):

```
cargo test                    # 51 tests: modules, ipc goldens, theme
cargo build --release         # opt-level 3, lto, 1 codegen unit, abort, strip
```

Render layer parity:

```
cd ui && npm test             # node parity checks against the goldens
```

Shell (desktop dev preview; needs the platform webview dev packages):

```
cargo run --features shell --manifest-path src-tauri/Cargo.toml
```

Mobile targets follow the standard Tauri v2 flow (`tauri android init`,
then build from `src-tauri/`); the release profile is already pinned in
`Cargo.toml`. There is no remote build: no runner, no pipeline, all
artifacts are produced locally.

## Storage map

Everything persists as versioned bincode snapshots in the app data
directory (`<data>/phantom/`), written atomically via temp-file-then-
rename:

| File              | Contents                                  |
| ----------------- | ----------------------------------------- |
| `spaces.bin`      | the whole space book                      |
| `form_drafts.bin` | the draft vault, TTL-purged on restore    |
| `flags.bin`       | flag overrides over compiled-in defaults  |

A corrupt or foreign-version snapshot quarantines itself (`*.bad`) and
the module falls back to its default; a launch never fails over stale
bytes.

## Isolation rules

- Drafts are keyed by `(space, origin, form id)`; origins normalize to
  `scheme://host[:port]`, so one space, scheme or port can never read
  another's data.
- Field names matching password/token/card hints are dropped on save
  and never reach the disk, in both themes of "sensitive".
- Space ids are opaque `u64`s end to end; the render layer never
  constructs or parses one.

## Wire

`docs/wire.md` pins the frame format. Golden byte arrays exist on both
sides of the boundary and must pass together.

## Rendering engine note

The chrome (spaces, omnibox, tabs, menus, panels, theme) is one hundred
percent this tree's own code, from the Rust core to the CSS tokens. Page
content on each platform is painted by the platform's built-in web
view — the same engine every third-party browser on that platform uses.
Nothing is bundled, forked, or linked from any external browser code
base, no services are called, and nothing phones home: the app makes
exactly the requests the user types. The shell module is the only file
that touches the platform, so a future engine swap is contained there.

## Zero telemetry

No metrics, no crash reporters, no background fetches, no remote
config. Feature flags are local values with local overrides.
