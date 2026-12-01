# Collaborator memory ledger

This ledger is where two engineers (or two working sessions) on the same
repository share memory. It exists because a conversation transcript dies
with its session: the next session starts knowing nothing. Everything durable
that was learned or observed goes here, in the repository, where any
collaborator can read it before their first command.

Formal product decisions live in [`notion/DECISIONS.md`](../notion/DECISIONS.md);
this ledger holds episodes (what happened, what was learned) and pointers.

**How paired collaborators use it:**

1. **Before starting work**: read the whole ledger. If your task appears in
   an episode, you inherit that context; do not re-derive it.
2. **When finishing work**: append one entry per distinct lesson, dated, with
   confidence stated (verified: reproducible proof exists; observed: happened
   once, plausible generalization; assumed: untested belief).
3. **When stopping mid-work**: write an open handoff in
   [`HANDOFF.md`](HANDOFF.md) so the next session can continue without
   reading your transcript.
4. **When correcting the past**: supersede, never rewrite. Mark the old entry
   `[SUPERSEDED by L-xxx]` and add the new one. Ledger history is evidence.

---

## Episodes (L-)

### L-001: Local Windows cross-compile pipeline exists
*2026-11-29, confidence: verified*

The desktop shell (`apps/desktop`) builds from a Linux sandbox to
`x86_64-pc-windows-msvc` entirely locally. Toolchain lives in the workspace
and persists across environment recycles:

- LLVM/clang 19.1.7 (`clang-cl`, `lld-link`, `llvm-rc`, `llvm-ar`) extracted
  root-free from Debian trixie debs into `desktop-build/llvm-root/`.
- `cargo-xwin` 0.24.2; Windows CRT and SDK cached in
  `desktop-build/.xwin-cache/` (keep it).
- vkd3d 2.2 built from source with the HLSL front-end into
  `desktop-build/vkd3d-inst/` (flex, bison, vulkan and spirv headers staged
  root-free under `desktop-build/build-tools/` and `build-headers/`).
- A vendored, patched gpui 0.2.2 (see L-002) wired through
  `[patch.crates-io]` in the build workspace copy.
- An fxc-compatible shim at `desktop-build/bin/fxc` that compiles gpui's HLSL
  via vkd3d and emits `/Fh`-format headers (see L-003).

Rebuild: export PATH, LD_LIBRARY_PATH, XWIN_CACHE_DIR, GPUI_FXC_PATH plus
`CARGO_BUILD_JOBS=2` and `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`, then
`cargo xwin build --release --target x86_64-pc-windows-msvc` in the build
workspace copy under `desktop-build/src/apps/desktop`.

### L-002: gpui 0.2.2 cannot cross-compile unpatched
*2026-11-29, confidence: verified*

Two upstream defects block cross-compilation: (a) gpui's build script gates
`windows::build()` behind a host cfg, so cross-builds skip generating
`shaders_bytes.rs`; (b) `embed-resource` is declared under a target-specific
build-dependencies section, which resolves against the host and is therefore
absent on Linux. Fixing both in the vendor copy is about ten lines; an
upstream PR would remove the local vendor patch entirely (backlog card on
the board).

### L-003: fxc shim contract
*2026-11-29, confidence: verified*

gpui's Windows shader pipeline calls fxc with
`/T <target> /E <entry> /Fh <out.h> /Vn <var> /O3 <shader.hlsl>` and its
build script parses the header by finding `const BYTE`, taking everything
after `=`, and swapping braces for brackets. The shim must emit
`const BYTE <var>[] = { 68, 88, 66, 67, ... };`: decimal byte arrays are
valid. vkd3d resolves `#include` relative to the working directory, so the
shim changes into the shader file's directory before compiling. All 14 gpui
shader entry points (7 modules, vertex and fragment) compile at `vs_4_1` /
`ps_4_1` targets with vkd3d 2.2.

### L-004: Environment resource limits for large Rust builds
*2026-11-29, confidence: observed*

- The `windows` 0.61.3 crate OOM-killed `rustc` at default settings
  (opt-level 3, codegen-units 1, thin LTO). `-j2` plus
  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` fixed it without giving up LTO.
- Disk is the scarcer resource (10 GB root): a full dependency tree plus SDK
  caches plus three build attempts filled it once. Prune registry cache and
  stale build trees before a long build; keep `target/` itself.
- Environment recycles preserve workspace files but purge secrets-shaped
  paths: the token file under `.secrets/` was lost in the 2026-11-30 recycle
  while scripts and build artifacts survived. Custody rule: restore tokens
  from the owner immediately; all tooling reads the token by path at call
  time, so restoring the file restores every operation with zero code
  changes.

### L-005: Release conventions
*2026-11-29, confidence: verified*

Assets are named `phantom-<area>-<semver>.<ext>`. Upload goes to the
`uploads.github.com` endpoint
(`POST .../releases/<id>/assets?name=<name>`, `Content-Type:
application/octet-stream`), verification goes through the assets list API
(name, byte size, `uploaded` state), and every asset's SHA-256 is recorded
with the release. The desktop artifact
`phantom-desktop-0.1.0.exe` is 13,922,304 bytes with SHA-256
`5d555597be4696fbc30eef819aa69e445097de1670c7947fa52605d30852a5fa`. It was
attached to release `v0.1.0` on 2026-12-01 (asset id 807172081) and
verified through the assets list API: exact name, byte size, `uploaded`
state, and digest all match. *[Partially superseded by L-006: that asset
was console-subsystem and silent; it was deleted and replaced on
2026-12-01.]*

### L-006: The 0.1.0 desktop asset was broken; rebuilt with launch fixes
*2026-12-01, confidence: verified*

The owner reported the shipped exe opens a console and exits instantly.
Two root causes confirmed: the PE header carried subsystem 3 (console), so
Windows flashed a terminal that died with the process, and startup ran
with no diagnostics, so profile and database `.expect()` panics exited
silently in a windowed build. Fixes landed through PR #8 (merge
`3031925`): the windowed-subsystem attribute for release builds, a boot
log at `%TEMP%\phantom-boot.log`, a fatal-error MessageBoxW pointing at
the log, and installer-config profile resolution (`phantom.conf` next to
the executable). The asset was rebuilt from the fixed sources and replaced
on release `v0.1.0` per gate G5 rollback (delete asset 807172081, upload,
verify): `phantom-desktop-0.1.0.exe` is now 13,921,280 bytes, SHA-256
`102193cdc430583576e948933e3b8d877fb097f2213bbd8e4eb1dacff2b91577`
(asset id 816024827). The installer
`phantom-desktop-0.1.0-setup.exe` (4,064,936 bytes, SHA-256
`5645147c5366610729baf7f4ee635fcb067c456aba09b581e61f750d56570a74`,
asset id 816024979) landed through PR #9 and writes the chosen data
directory into `phantom.conf`. Both PE headers verify as subsystem 2
(windowed). Headless wine verification is impossible in this environment:
the host syscall filter SIGSYS-kills wineboot even with the tool sandbox
disabled. Static PE verification is therefore the local standard, and the
real-machine launch remains the acceptance test for decision D-001.

### L-007: Cross-compile pipeline restoration after the recycle purge
*2026-12-01, confidence: verified*

The recycle gutted the toolchain (rust, cargo-xwin, llvm-root, the xwin
cache headers, the gpui vendor body) while keeping the xwin libs, vkd3d,
the fxc shim, and the two patched gpui files. Restoration procedure, now
part of the rebuild path alongside L-001:

1. rustup minimal with the `x86_64-pc-windows-msvc` target, then
   `cargo install cargo-xwin --version 0.24.2`.
2. LLVM 19.1.7 root-free from trixie debs into `desktop-build/llvm-root`;
   `libclang-common-19-dev` is mandatory: it carries the clang builtin
   headers (`stddef.h`) that cross-compiling C crates need.
3. clang-cl is a wrapper script: Debian ships no standalone clang-cl, and
   cc-rs hands over `/imsvc <dir>` as separate argv tokens, which clang-cl
   drops as unused arguments (silently, behind
   `-Wno-unused-command-line-argument`). The wrapper joins each pair into
   the attached `/imsvc<dir>` form; without it the ucrt headers are
   unfindable and every C-depending crate fails at its first CRT include.
4. A partial xwin cache (cppwinrt only) must be deleted so cargo-xwin
   re-downloads the full CRT and SDK.
5. The vendored gpui lost its body: restore from the crates.io 0.2.2
   tarball and re-apply the two patched files (target-driven build.rs,
   unconditional `[build-dependencies]` embed-resource) per L-002.
6. Even single-threaded, the `windows` crate SIGKILLed rustc under
   opt-level 3 with 3 GB of RAM: a root profile override
   `[profile.release.package."windows"]` with `opt-level = 1` fixed it.
   FFI glue; no practical runtime cost. `CARGO_BUILD_JOBS=1` plus
   `codegen-units = 16` remain the baseline limits.

---

## Do not forget

- The token lives outside any git path, mode 0600, referenced by path only.
- Never commit directly to `main`; never touch existing release assets.
- The `target/` directory in the build workspace is load-bearing cache.
- When a gate fails three times the same way, amend the protocol instead of
  re-blaming the author.
