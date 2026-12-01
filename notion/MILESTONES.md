# Milestone tracker

Per-criterion status for the roadmap in [`ROADMAP.md`](ROADMAP.md). A
criterion is met only with evidence, linked or named. Last updated:
2026-12-01.

## v0.1.x: stabilize

| Criterion | Status | Evidence |
| --- | --- | --- |
| Desktop artifact attached to `v0.1.0` with recorded SHA-256 | met | rebuilt 2026-12-01 after the launch fix (ledger L-006): portable exe and setup wizard verified via the assets API, digests in the release notes |
| Windows rendering verification of the cross-built artifact | pending | acceptance test for D-001; needs one real-machine run by the owner |
| Installer plus code signing | in progress | NSIS wizard shipped through PR #9 (`install/`); code signing outstanding (risk R-001) |
| Crash reporting with privacy-first defaults | not started | board backlog item 4; policy in [`../gortex/SECURITY.md`](../gortex/SECURITY.md) |

**Exit**: a stranger downloads the desktop exe from the release page,
installs it, and daily-drives the shell on Windows 10 or 11 without manual
workarounds.

## v0.2: deepen

| Criterion | Status | Evidence |
| --- | --- | --- |
| Per-space data isolation audit | not started | audit pass over state stores, findings recorded |
| Performance budgets measured and recorded | not started | definitions fixed in [`METRICS.md`](METRICS.md); budget: startup under 1.5 s, memory ceiling per space |
| Omnibox ranking improvements with tests | not started | ranking fallback example in [`../gortex/PRE-FLIGHT.md`](../gortex/PRE-FLIGHT.md) |
| Mobile rebuild on Tauri v2 reviewed for parity | in progress | core merged (D-003); parity list against the desktop shell outstanding |

**Exit**: budgets measured on every release and reported in the release
notes; parity list closed or consciously deferred per item.

## v0.3: distribution

| Criterion | Status | Evidence |
| --- | --- | --- |
| Mobile distribution path decided (store versus direct) | not started | decision entry when made |
| Auto-update channel for the desktop shell | not started | board backlog item 5; telemetry posture in [`../gortex/SECURITY.md`](../gortex/SECURITY.md) |
| Mobile feedback loop with crash-free sessions | not started | depends on opt-in reporting; metric in [`METRICS.md`](METRICS.md) |

**Exit**: both artifacts have a repeatable distribution path and a
telemetry-free feedback channel the owner can act on.
