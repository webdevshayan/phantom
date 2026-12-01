# Roadmap

Milestones carry scope and exit criteria. Exit criteria are checkable facts,
not feelings. Last updated: 2026-11-30.

## v0.1.x: stabilize

Scope: make what already ships trustworthy.

- Windows rendering verification of the cross-built desktop artifact
  (acceptance test for decision D-001).
- Desktop artifact attached to release `v0.1.0` with recorded SHA-256.
- Installer plus code signing (removes SmartScreen friction).
- Crash reporting with privacy-first defaults.

**Exit criterion**: a stranger downloads the desktop exe from the release
page, installs it, and daily-drives the shell on Windows 10 or 11 without
manual workarounds.

## v0.2: deepen

Scope: performance and correctness budgets for the desktop shell, and
mobile rebuild on the pivoted stack.

- Per-space data isolation audit (no state bleed between spaces).
- Performance budget: startup under 1.5 seconds on mid-range hardware;
  memory ceiling per space, measured and recorded per release.
- Omnibox ranking improvements with test coverage.
- Mobile crate rebuilt on Tauri v2 with feature parity review against the
  desktop shell (decision D-003).

**Exit criterion**: budgets measured on every release and reported in the
release notes; mobile parity list closed or consciously deferred per item.

## v0.3: distribution

Scope: getting both artifacts into more hands.

- Mobile distribution decision (store versus direct APK), informed by the
  on-device feedback loop.
- Auto-update channel for the desktop shell (release feed check).
- On-device feedback loop for mobile (crash-free sessions as the metric).

**Exit criterion**: both artifacts have a repeatable distribution path and a
telemetry-free feedback channel that the owner can act on.
