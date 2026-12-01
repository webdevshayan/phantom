# Local build reference

All binaries are built locally; there are no hosted build pipelines. This
file is the quick reference; the verified toolchain details and their
history live in [`agent-memory/LEDGER.md`](../agent-memory/LEDGER.md)
(episodes L-001 through L-005). Gate G3 applies to everything here.

## Desktop shell (Windows target, cross-built from Linux)

Crate: `apps/desktop`, binary `phantom`. Target:
`x86_64-pc-windows-msvc` through `cargo-xwin`.

Environment (all paths are machine-side build workspace paths):

- `PATH`: include the LLVM 19 toolchain root (`clang-cl`, `lld-link`,
  `llvm-rc`, `llvm-ar`).
- `LD_LIBRARY_PATH`: LLVM libraries for the toolchain binaries.
- `XWIN_CACHE_DIR`: cached Windows CRT and SDK (keep this cache).
- `GPUI_FXC_PATH`: the fxc-compatible shim that compiles gpui HLSL through
  vkd3d and emits `/Fh`-format headers.
- `CARGO_BUILD_JOBS=2` and `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`:
  resource limits that keep the `windows` crate from exhausting memory
  without giving up link-time optimization.

Command, run in the build workspace copy of `apps/desktop`:

```sh
cargo xwin build --release --target x86_64-pc-windows-msvc
```

The vendored gpui patch (episode L-002) must be present; upstreaming it
removes the patch. Shader compilation goes through the fxc shim (episode
L-003); all 14 gpui shader entry points compile at `vs_4_1` / `ps_4_1`.

## Mobile (Android)

Crates: `apps/mobile` core plus the Tauri v2 app whose shell and generated
Android project live under `src-tauri/` (project package `dev.phantom.mobile`).
Build through the Tauri v2 path; output is `phantom-mobile-<semver>.apk`.
The generated tree under `src-tauri/gen/` is machine-regenerable; treat it
as build output even though it is currently tracked.

## Resource discipline

- Disk is the scarce resource. Before a long build: prune the cargo
  registry cache and stale build trees; keep `target/` itself, it is
  load-bearing cache (episode L-004).
- Environment recycles preserve workspace files but may purge
  credential-shaped paths; the custody rule in
  [`SECURITY.md`](SECURITY.md) means restoring the credential file restores
  every operation.

## Proof of build

An artifact exists when its bytes are verified: record byte size and
SHA-256 next to the build, then per gate G5 with the release. "It compiled"
is not proof; the hash is.
