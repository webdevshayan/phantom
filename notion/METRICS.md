# Metric definitions

Numbers are only comparable across releases when the definitions are fixed
before the first measurement. Each metric here states its definition, its
budget or target, and where the value is recorded. Last updated: 2026-12-01.

## Startup time

- **Definition**: cold start (no prior instance, no warm caches beyond the
  state store) to first painted frame, median of ten runs.
- **Reference hardware**: one fixed mid-range machine, named in the release
  notes so numbers stay comparable.
- **Budget (v0.2)**: under 1.5 seconds.

## Memory per space

- **Definition**: resident set size of the running shell with one space and
  five tabs open, measured after five minutes idle.
- **Budget (v0.2)**: a ceiling is recorded per release; regressions beyond
  ten percent are a High review finding against the release.

## Crash-free sessions (mobile and desktop, once reporting exists)

- **Definition**: sessions ending without a crash divided by total
  sessions, over a release window.
- **Precondition**: opt-in crash reporting only, per the telemetry posture
  in [`../gortex/SECURITY.md`](../gortex/SECURITY.md). No measurement
  exists before that ships, and none is faked.

## Release asset checks (gate G5)

- **Definition**: for every attached artifact, all four hold: name matches
  `phantom-<area>-<semver>.<ext>`, byte size matches the build record,
  assets API state is `uploaded`, SHA-256 matches the recorded digest.
- **Recorded**: in the release notes, every release, no exceptions.

## Gate health

- **Definition**: G1 and G2 pass on every change; G3 on code changes; G4 on
  every PR; G5 on every release.
- **Signal**: a gate failing three times the same way is a protocol defect,
  not an author defect; amend the protocol
  ([`../gortex/GATES.md`](../gortex/GATES.md), gate discipline).

Values land in release notes and roll up into
[`MILESTONES.md`](MILESTONES.md) evidence columns.
