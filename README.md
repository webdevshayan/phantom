# Phantom

A local-first browser in two shapes: a desktop shell and a mobile
companion, sharing one engineering protocol.

- **Desktop** (`apps/desktop`): Rust with GPUI chrome over wry webviews.
  Spaces, tabs, omnibox, per-space data isolation, SQLite state. Crate
  `phantom-desktop`, binary `phantom`, Windows-first.
- **Mobile** (`apps/mobile`): Rust core with Tauri v2
  (`apps/mobile/src-tauri/` holds the crate and config). The app shell and
  the generated Android project (`src-tauri/gen/android`, package
  `dev.phantom.mobile`) live in the root `src-tauri/` tree.

## Repository layout

| Path | What it holds |
| --- | --- |
| `apps/desktop/` | Desktop shell crate (Rust, GPUI + wry) |
| `apps/mobile/` | Mobile core crate (Rust, Tauri v2) |
| `src-tauri/` | Mobile app shell assets and the generated Android project |
| `GORETEX.md` | The binding engineering protocol: start here |
| `gortex/` | Protocol mechanics: pre-flight, gates, review, custody, build reference, scan tools |
| `agent-memory/` | Shared collaborator memory: ledger, handoffs, snapshot, formats |
| `notion/` | Project and product hub: board, roadmap, milestones, risks, metrics, decisions |
| `skills/` | Step-by-step procedures: steward, release cut, cartography, review, artifacts, vocabulary |

## How changes land

Every change follows [`GORETEX.md`](GORETEX.md): a written pre-flight
declaration, one concern per branch, many small atomic commits, every
applicable gate passing (see [`gortex/GATES.md`](gortex/GATES.md)), and a
pull request with Problem, Solution, How to Test. Nothing merges with open
Critical or High findings (see [`gortex/REVIEW.md`](gortex/REVIEW.md)).
Direct commits to `main` do not happen.

## Releases

Assets are named `phantom-<area>-<semver>.<ext>` on GitHub Releases. Every
asset's byte size and SHA-256 are recorded with the release, and the asset
list is verified through the API after upload. Build steps are local only;
see [`gortex/BUILD.md`](gortex/BUILD.md).
