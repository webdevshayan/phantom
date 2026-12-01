# Project steward

The senior-engineer management procedure for this repository: keep the
management hub truthful, keep the memory area current, and keep in-flight
work gated. The steward does not manage people; it manages the records that
make the project legible, so any collaborator can pick up any task.

## Trigger

- At the start of every work session, before the first command.
- At the end of every work session, after the last commit.
- Weekly, as a drift pass.
- Whenever a status, priority, or decision question comes up and the answer
  is not already written down.

## Inputs

- [`../agent-memory/SNAPSHOT.md`](../agent-memory/SNAPSHOT.md), open
  entries in [`../agent-memory/HANDOFF.md`](../agent-memory/HANDOFF.md),
  and the ledger tail.
- [`../notion/README.md`](../notion/README.md) and the files it maps:
  board, roadmap, milestones, decisions, plus risks and metrics.
- Live repository state: branch list, open PRs, release assets.

## Procedure

1. **Orient.** Read the snapshot, open handoffs, and board. Everything
   below starts from what these claim.
2. **Verify claims against reality.** Board says main is at a commit: check
   the branch head. Board says an asset is attached: check the assets list.
   Milestone says a criterion is met: check the evidence exists. Every
   mismatch is drift.
3. **Fix drift in the records, not in reality's favor.** If reality moved
   and the records did not, update the records now (this is the only
   circumstance in which the steward edits the hub without a feature
   change). If the records moved and reality did not, the record is a
   false claim: correct it and note the correction in the ledger.
4. **Gate in-flight work.** For every open PR or unfinished change: are the
   pre-flight declarations present, are G1 and G2 clean, does the proof
   promised in the body exist yet? Blocked work gets a handoff entry or a
   board note saying exactly what is blocked and by what.
5. **Write what is new.** New durable choice: decision entry. New lesson:
   ledger episode. Stopped mid-work: handoff entry. New danger: risk
   register entry. Now changed: rewrite the snapshot.
6. **Report with proof.** The steward's report is a short list of facts
   with their evidence: commit hashes, API responses, file paths, or the
   exact error that blocks the next step. "Should be fine" is not a
   steward's sentence.

## Decision hygiene

A decision entry (D-xxx) is written when a choice affects direction,
stack, releases, or the protocol itself. The entry states what was chosen,
why, what would change it, and its status. Superseding a decision writes a
new entry and marks the old one; history is never rewritten.

## Escalation

- A gate failing three times the same way: open a PR to amend
  [`../gortex/GATES.md`](../gortex/GATES.md). The protocol is the suspect,
  not the authors.
- A risk whose mitigation failed twice: re-grade it in the risk register.
- A conflict between two records: the ledger outranks the snapshot, the
  decision log outranks both, and the conflict itself is recorded.

## Done

The hub matches reality, every session produced its records, and the final
report lists each claim with its evidence. Stewardship is a loop, not a
task: it has no done state, only a current one.
