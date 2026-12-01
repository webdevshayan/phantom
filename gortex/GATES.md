# Quality gates

Gates are cheap, blocking checks. A change passes every applicable gate or it
does not land; there is no "passed with warnings" state. Each gate states its
trigger (when it applies), its check, and its fail action (what the author
must do, not just what went wrong).

## G1: Vocabulary gate

- **Trigger**: any file that names or describes project concepts.
- **Check**: the file uses the canonical vocabulary consistently and passes
  `bash gortex/vocab-scan.sh`, which defines and enforces the banned
  meta-talk word list and the typography rules. Reference collaborators,
  engineers, operators, and tools by what they do.
- **Canonical vocabulary**:
  - *desktop shell*: the GPUI chrome over wry webviews (never "desktop app
    chrome", never "window manager").
  - *space*: a top-level browsing workspace, the unit the shell switches
    between; a *tab* lives inside a space.
  - *crate* `phantom-desktop`, *binary* `phantom`: exact identifiers.
  - *mobile crate*: Rust with Tauri v2 (never the old stack names).
  - *asset*: a downloadable file attached to a GitHub release.
  - *episode* / *decision*: the two record types in `agent-memory/LEDGER.md`
    and `notion/DECISIONS.md`.
- **Fail action**: rewrite the offending text; do not add a footnote
  redefining the term locally.

## G2: Security gate

- **Trigger**: every change, without exception.
- **Check**: the diff contains no credential-shaped strings: token prefixes
  (`ghp_`, `github_pat_`), cloud keys (`AKIA`), private key blocks, auth
  headers with embedded values, connection strings with passwords. No file
  references a credential's value; only its location convention.
- **Custody rules**: the token lives in the environment (`GH_TOKEN`) or an
  owner-managed 0600 file outside any git path. It travels in Authorization
  headers only. It never appears on a command line, in a log, in a tracked
  file, or in a PR description.
- **Fail action**: remove the material, rotate any credential that may have
  been exposed, and record the incident as an episode in the ledger.

## G3: Build and test gate

- **Trigger**: any change under `apps/` or any change to a `Cargo.toml`.
- **Check**: `cargo check` passes for the touched crate; where tests exist,
  `cargo test` passes. For desktop shell changes, the Windows target compiles
  through the local cross-compile pipeline (rebuild procedure in the ledger,
  episode L-001). For mobile changes, the Tauri v2 build path completes.
- **Known environment limits** (documented, not excuses): the `windows` crate
  needs `-j2` and `codegen-units=16` locally to avoid OOM; keep the `target/`
  cache. Disk fills fast: prune registry cache and stale build trees before
  long builds.
- **Fail action**: fix and re-run. If the failure is environmental rather
  than logical, the PR must quote the exact error and state why it is
  environmental.

## G4: Review gate

- **Trigger**: every PR.
- **Check**: the PR body has all three sections, non-empty and specific:
  **Problem** (what is wrong or missing, with evidence), **Solution** (what
  this PR does, as a file map or change list), **How to Test** (steps a
  reviewer can actually run, including exact API calls or commands). One
  logical change per PR. Commits are incremental and each one builds. No em
  dashes and no meta-talk jargon anywhere in the body.
- **Fail action**: the author completes the body before requesting review;
  reviewers decline a PR missing a section.

## G5: Release gate

- **Trigger**: cutting or amending any GitHub release.
- **Check**:
  1. Assets are named `phantom-<area>-<semver>.<ext>` (for example
     `phantom-desktop-0.1.0.exe`, `phantom-mobile-0.1.0.apk`).
  2. Every artifact has a recorded SHA-256 in the release notes or the board
     notes.
  3. The asset list is verified via the API after upload: name, byte size,
     and `uploaded` state for every artifact.
  4. Release notes state what is verified and what is not (for example:
     cross-built binaries pending on-platform verification).
- **Fail action**: delete and re-upload the offending asset; never leave a
  partially-uploaded or wrongly-named asset in place.

## Gate discipline

Gates are run by the change's author, recorded in the PR body as a short
"Gate results" block, and spot-checked by the reviewer. Automatable gates
(G1, G2, parts of G3 and G5) belong in `skills/`: see
[`release-cut`](../skills/release-cut/SKILL.md) for the release flow and
[`project-steward`](../skills/project-steward/SKILL.md) for gate enforcement
in day-to-day work. A gate that keeps failing the same way is a signal the
protocol needs amending, not that authors need lecturing: open a PR against
[`GORETEX.md`](../GORETEX.md).
