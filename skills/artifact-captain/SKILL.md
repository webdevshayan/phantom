# Artifact captain

The build-and-attach procedure for release artifacts. Build facts and
environment limits live in [`../gortex/BUILD.md`](../gortex/BUILD.md) and
ledger episodes L-001 through L-005; release-side rules live with the
release-cut procedure. This procedure owns producing the bytes and getting
them verified onto the release.

## Trigger

- A release needs an artifact that does not exist yet.
- An existing artifact must be rebuilt (for example after a shader or
  linking fix).

## Desktop artifact (Windows target, cross-built from Linux)

1. **Restore the environment** exactly as [`../gortex/BUILD.md`](../gortex/BUILD.md)
   specifies: PATH with the LLVM 19 toolchain, `LD_LIBRARY_PATH`,
   `XWIN_CACHE_DIR`, `GPUI_FXC_PATH`, `CARGO_BUILD_JOBS=2`,
   `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`.
2. **Prune before building**: registry cache and stale build trees; keep
   `target/`.
3. **Build**: `cargo xwin build --release --target x86_64-pc-windows-msvc`
   in the build workspace copy. The vendored gpui patch must be wired
   through `[patch.crates-io]` (episode L-002).
4. **Verify the bytes**: check the PE32+ magic, record byte size and
   SHA-256 next to the build. A build without a recorded digest did not
   happen (G3).
5. **Name it**: `phantom-desktop-<semver>.exe`.

## Mobile artifact (Android)

1. Build through the Tauri v2 path (crate under `apps/mobile/src-tauri/`).
2. Verify and record byte size and SHA-256.
3. Name it: `phantom-mobile-<semver>.apk`.

## Attach to the release

Hand off to the release-cut procedure (preconditions, upload endpoint,
API verification, digest recording). The captain's proof obligation ends
when the assets list shows the artifact with the exact recorded size in
`uploaded` state.

## Failure discipline

- Report the exact error text, every time. A summarized error is a
  different error.
- One silent-context retry is allowed (same command, fresh state); a
  second failure stops the procedure and records the blocker in a handoff
  entry with the reproduction steps.
- Environmental failures (permissions, disk, memory) are labeled as such,
  with the evidence, per gate G3.
