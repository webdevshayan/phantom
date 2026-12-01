# Live board

Card states map to reality, not intention. A card in In progress names its
owner and its proof of done. Last updated: 2026-12-01.

## Done

- [x] Desktop shell crate: GPUI chrome, tab strip, omnibox, spaces, settings
      window; domain, infra, ui, webview layering. Merged to `main`.
- [x] Mobile native core merged; stack pivot recorded as decision D-003
      (Rust with Tauri v2 is the mobile path).
- [x] `v0.1.0` release shipped with `phantom-mobile-0.1.0.apk`.
- [x] Local Windows cross-compile pipeline: LLVM 19, cargo-xwin, vkd3d 2.2,
      fxc-compatible shim. Rebuild procedure recorded (ledger L-001).
- [x] Desktop artifact cross-built and attached to release `v0.1.0`:
      `phantom-desktop-0.1.0.exe`, 13,922,304 bytes, SHA-256
      `5d555597be4696fbc30eef819aa69e445097de1670c7947fa52605d30852a5fa`;
      asset verified through the assets list API (exact name, byte size,
      `uploaded` state, matching digest) on 2026-12-01.
- [x] Engineering workspace landed: 31 root-level files (protocol root,
      gortex mechanics, memory area, management hub, procedures tree)
      merged through PR #6 (merge commit `699eaca`, 2026-12-01); the PR
      carried exactly the 31 files its pre-flight declares.
- [x] Launch fixes merged through PR #8 (merge `3031925`): windowed
      subsystem, boot log, fatal-error dialog, installer-config profile
      resolution. Root cause of the console-flash report confirmed in the
      PE header (subsystem 3) and fixed (ledger L-006).
- [x] Installer shipped through PR #9 (merge `b0b6758`): `install/` NSIS
      wizard with install-directory and data-directory pages, per-user
      uninstall entry, `phantom.conf` output. makensis compiles it
      root-free; the built setup exe verifies as windowed.
- [x] Desktop assets rebuilt and replaced on `v0.1.0` (2026-12-01): broken
      asset deleted, fixed portable exe and setup wizard uploaded, digests
      and verification status in the release notes; both verified through
      the assets API (ledger L-006).

## In progress

- [ ] Windows rendering verification on a real machine (needs the owner:
      run the setup, install, launch, report painting behavior and any
      glitch). This is the acceptance test for decision D-001. Headless
      wine verification is closed without a screenshot: the environment's
      syscall filter kills wine (handoff H-2).

## Backlog (ordered)

1. Upstream the gpui cross-compile fix (host cfg gate plus embed-resource
   build dependencies) as a PR against the gpui repository; removes the
   local vendor patch (ledger L-002).
2. Code signing for the installer; the unsigned wizard triggers
   SmartScreen warnings (risk R-001).
3. WebView2 runtime presence check and first-run bootstrap guidance
   (risk R-002).
4. Crash reporting with privacy-first defaults (telemetry posture in
   gortex/SECURITY.md).
5. Auto-update channel (release feed check on startup).

## Parked

- Third-party extension surface.
- Profile sync across devices.
