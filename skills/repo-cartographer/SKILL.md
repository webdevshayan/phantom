# Repo cartographer

The mapping procedure that feeds pre-flight: before any non-trivial change,
produce an accurate map of the territory the change touches. Gate G4
reviewers judge the change against this map, so a wrong map poisons the
whole change.

## Trigger

- Before writing the pre-flight declarations for any change that touches
  more than one file, any build file, or any release surface.
- Before reviewing a change whose blast radius is unclear.
- When the gortex graph is unavailable and structure questions must be
  answered from the tree itself.

## Procedure

1. **Fetch the tree.** From a local clone (`git ls-files`) or the trees
   endpoint (`GET /repos/<repo>/git/trees/<branch>?recursive=1`). Note the
   truncation flag; a truncated tree is a partial map and says so.
2. **Map the crates.** Every `Cargo.toml`, its package name, and its
   workspace membership. Current shape: `apps/desktop` (crate
   `phantom-desktop`), `apps/mobile` with its Tauri app under
   `apps/mobile/src-tauri/`, and the root `src-tauri/` tree holding app
   shell assets and the generated Android project.
3. **Map the edges.** Path dependencies, feature flags, build scripts, and
   generated-code boundaries (`src-tauri/gen/` is machine-regenerable;
   treat edits there as build output, not source).
4. **Derive the blast radius.** Work backward from the touched paths: every
   crate that depends on them, every artifact that embeds them, every
   release asset that contains the artifacts, every doc that describes
   them.
5. **List off-limits.** Branches that must not be touched
   (`mobile-native-core` without explicit approval), existing release
   assets, finalized PR descriptions, and anything outside the declared
   scope that sits adjacent enough to invite refactor bait.
6. **Emit the declarations.** Produce the six pre-flight declarations
   (scope, blast radius, off-limits, proof, rollback, secrets posture)
   using the template in
   [`../gortex/PRE-FLIGHT.md`](../gortex/PRE-FLIGHT.md). The map appendix
   (files and edges) goes into the PR body.

## Sources of truth, ranked

1. The tree itself (what is actually there).
2. The manifests and configs (what the build actually does).
3. [`../.gortex.yaml`](../.gortex.yaml) tracked paths (what the graph
   indexes).
4. Documentation, including this tree (claims that the tree must confirm).

## Done

The declarations exist, each one checkable, and the PR body carries the
map appendix. If any declaration cannot be written precisely, the change
is not understood well enough to start.
