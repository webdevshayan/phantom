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

## In progress

- [ ] Headless verification of the desktop artifact (wine + virtual
      framebuffer + screenshot). Owner: project steward. Proof: screenshot
      captured and analyzed; findings recorded in the ledger, whatever they
      are. Currently blocked on environment permissions (handoff H-2).
- [ ] Windows rendering verification on a real machine (needs the owner:
      run the exe, report painting behavior and any glitch). This is the
      acceptance test for decision D-001.

## Backlog (ordered)

1. Upstream the gpui cross-compile fix (host cfg gate plus embed-resource
   build dependencies) as a PR against the gpui repository; removes the
   local vendor patch (ledger L-002).
2. Windows installer (single-file or MSI) plus code signing; the raw exe
   triggers SmartScreen warnings (risk R-001).
3. WebView2 runtime presence check and first-run bootstrap guidance
   (risk R-002).
4. Crash reporting with privacy-first defaults (telemetry posture in
   gortex/SECURITY.md).
5. Auto-update channel (release feed check on startup).

## Parked

- Third-party extension surface.
- Profile sync across devices.
