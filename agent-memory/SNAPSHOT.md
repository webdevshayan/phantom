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

- `v0.1.0` carries three assets: `phantom-mobile-0.1.0.apk`,
  `phantom-desktop-0.1.0.exe` (13,921,280 bytes, SHA-256
  `102193cdc430583576e948933e3b8d877fb097f2213bbd8e4eb1dacff2b91577`), and
  `phantom-desktop-0.1.0-setup.exe` (4,064,936 bytes, SHA-256
  `5645147c5366610729baf7f4ee635fcb067c456aba09b581e61f750d56570a74`).
  The desktop exe was rebuilt on 2026-12-01 after the launch fix
  (ledger L-006): the original was console-subsystem and exited silently;
  it was deleted and replaced per gate G5. Both desktop PE headers verify
  as windowed (subsystem 2).

## Code state

- Desktop shell: merged and shipping (GPUI chrome over wry webviews,
  per-space isolation, SQLite state).
- Mobile: Rust core with Tauri v2 merged; the previous mobile stack exists
  only as merged history (decision D-003).

## In flight

- Windows-machine verification of the rebuilt desktop assets: pending the
  owner; this is the acceptance test for decision D-001. Headless wine
  verification is closed without a screenshot: the host syscall filter
  kills wine in this environment (handoff H-2, ledger L-006).

## Machine-side (not committed)

- Cross-compile toolchain under the build workspace (`desktop-build/`):
  rebuilt after the recycle purge per ledger L-007 (rust 1.100.1,
  cargo-xwin 0.24.2, LLVM 19.1.7 root-free with the clang-cl wrapper, fresh
  xwin cache, restored gpui vendor). Rebuild steps in
  [`../gortex/BUILD.md`](../gortex/BUILD.md).
- Credential at the owner-managed 0600 path outside any git tree; restore
  it from the owner after an environment recycle (custody rules in
  [`../gortex/SECURITY.md`](../gortex/SECURITY.md)).
