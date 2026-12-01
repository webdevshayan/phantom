# Current-state snapshot

One screen of what is true right now. Rewritten in place whenever reality
changes; history lives in [`LEDGER.md`](LEDGER.md) and the formal record in
[`../notion/DECISIONS.md`](../notion/DECISIONS.md). A new session reads this
file first. Last updated: 2026-12-01.

## Repository

- `main` is the only living branch; merged feature branches are kept as
  history (`feat/desktop-shell`, `feature/mobile-browser`, `feat/rust-mobile`,
  `fix/mobile-android-carrier`). `mobile-native-core` is dormant and is not
  deleted or modified without explicit owner approval.
- Root infrastructure landed on 2026-12-01 through the engineering
  workspace change (PR #6, merge commit `699eaca`): the protocol root,
  `gortex/`, `agent-memory/`, `notion/`, `skills/`, the repository readme,
  and the ignore list are on `main`.

## Releases

- `v0.1.0` carries both artifacts: `phantom-mobile-0.1.0.apk` and
  `phantom-desktop-0.1.0.exe` (13,922,304 bytes, SHA-256
  `5d555597be4696fbc30eef819aa69e445097de1670c7947fa52605d30852a5fa`,
  attached and verified through the assets list API).

## Code state

- Desktop shell: merged and shipping (GPUI chrome over wry webviews,
  per-space isolation, SQLite state).
- Mobile: Rust core with Tauri v2 merged; the previous mobile stack exists
  only as merged history (decision D-003).

## In flight

- Headless verification of the desktop artifact: blocked on environment
  permissions, see handoff H-2.
- Windows-machine verification of the desktop artifact: pending the owner;
  this is the acceptance test for decision D-001.

## Machine-side (not committed)

- Cross-compile toolchain under the build workspace (`desktop-build/`):
  LLVM 19, cargo-xwin cache, vkd3d 2.2, fxc-compatible shim. Rebuild steps
  in [`../gortex/BUILD.md`](../gortex/BUILD.md).
- Credential at the owner-managed 0600 path outside any git tree; restore
  it from the owner after an environment recycle (custody rules in
  [`../gortex/SECURITY.md`](../gortex/SECURITY.md)).
