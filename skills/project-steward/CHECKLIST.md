# Project steward checklist

The short form of [`SKILL.md`](SKILL.md). Check boxes, do not skip lines.

## Every session start

- [ ] Read [`../../agent-memory/SNAPSHOT.md`](../../agent-memory/SNAPSHOT.md).
- [ ] Read open entries in [`../../agent-memory/HANDOFF.md`](../../agent-memory/HANDOFF.md).
- [ ] Read [`../../notion/BOARD.md`](../../notion/BOARD.md) In progress and Backlog.
- [ ] Confirm `main` head matches what the snapshot claims.
- [ ] Confirm release assets match what the board claims (name, size, state).

## Per change in flight

- [ ] Pre-flight declarations exist and name the real scope.
- [ ] `bash gortex/vocab-scan.sh <dir>` passes (G1).
- [ ] `bash gortex/secret-scan.sh <dir>` passes (G2).
- [ ] Build or test proof exists for code changes (G3).
- [ ] PR body carries Problem, Solution, How to Test, gate results (G4).
- [ ] Board card updated the same day the change merges.

## Weekly drift pass

- [ ] Branch list checked; no stray branches; `mobile-native-core` untouched.
- [ ] Release assets verified through the assets list API.
- [ ] Milestone evidence columns still point at real evidence.
- [ ] Risk register: any mitigation that failed twice is re-graded.
- [ ] Ledger: no entry contradicted by a newer one without a SUPERSEDED mark.
- [ ] Snapshot rewritten if any "now" fact moved during the week.

## Every session end

- [ ] Episodes appended to the ledger for each distinct lesson.
- [ ] Handoff written if work stopped mid-flight (status OPEN, blockers named).
- [ ] Snapshot rewritten if reality moved.
- [ ] Board cards moved; card claims carry proof.
- [ ] Final report: every claim with its evidence, or the exact blocking error.
