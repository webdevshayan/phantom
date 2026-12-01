# Project and product hub

This directory is the management surface for the Phantom project and product,
modeled on how a product workspace is run: one live board, one roadmap, one
milestone tracker, one risk register, one set of fixed metric definitions,
one decision log, and a fixed maintenance ritual. If a status, priority, or
decision is not reflected here, it does not exist for planning purposes.

## File map

| File | What it holds |
| --- | --- |
| [`BOARD.md`](BOARD.md) | The live board: Done, In progress, Backlog, Parked |
| [`ROADMAP.md`](ROADMAP.md) | Milestones with scope and exit criteria |
| [`MILESTONES.md`](MILESTONES.md) | Per-criterion tracker with evidence columns |
| [`RISKS.md`](RISKS.md) | Risk register: likelihood, impact, mitigation, status |
| [`METRICS.md`](METRICS.md) | Fixed metric definitions, budgets, recording places |
| [`DECISIONS.md`](DECISIONS.md) | The formal decision log (D- entries) |

Durable lessons and build knowledge live across the tree in
[`agent-memory/LEDGER.md`](../agent-memory/LEDGER.md); this hub holds
state and intent, the ledger holds history and technique.

## Maintenance ritual

- **The author of any merged change** moves its card and updates the board
  the same day, in the merge follow-up docs commit or in the PR itself.
- **The project steward** (see
  [`skills/project-steward/SKILL.md`](../skills/project-steward/SKILL.md))
  reads this hub before starting any work and after finishing any work; it
  fixes drift, re-prioritizes, and writes new decisions into the log.
- **Every release** (see
  [`skills/release-cut/SKILL.md`](../skills/release-cut/SKILL.md)) updates
  the board, the roadmap if it closes a milestone, and the decision log.
- Drift found anywhere between this hub and reality is fixed here, never
  silently tolerated.

Last updated: 2026-12-01. Owner: project steward.
