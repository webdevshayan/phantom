# Record formats

The memory area has three record types, one reading order, and one write
order. Formats are fixed so that any collaborator can read any record
without guessing what a field means.

## Episode (L-xxx) - the lesson record

Lives in [`LEDGER.md`](LEDGER.md). Numbering is sequential and never reused.

```text
### L-xxx: <imperative title>
*<date>, confidence: verified | observed | assumed*

<what happened>, <what was learned>, <pointers to files, PRs, commands>
```

Confidence is honest: **verified** means reproducible proof exists;
**observed** means it happened once and the generalization is plausible;
**assumed** means it is an untested belief. Rules: supersede, never rewrite
(mark the old entry `[SUPERSEDED by L-yyy]`); one distinct lesson per
entry; commands and exact values beat prose.

## Handoff (H-n) - the mid-work swap record

Lives in [`HANDOFF.md`](HANDOFF.md). Written when a session stops before
its task is done; never deleted, closed entries are marked and kept.

```text
## H-n: <task> (OPEN | CLOSED)
*<date>, session: <who or which procedure>*

- **Done:** <what already exists, with proof>
- **Left:** <what remains, concretely>
- **Next command:** <the exact first command for the next session>
- **Blockers:** <what is preventing progress, or none>
```

## Snapshot - the now record

[`SNAPSHOT.md`](SNAPSHOT.md) is rewritten in place, never appended, and
always reflects the present. When the snapshot and the ledger disagree, the
ledger wins and the snapshot is stale until it is fixed.

## Reading order (new session)

1. [`SNAPSHOT.md`](SNAPSHOT.md) - what is true now.
2. [`HANDOFF.md`](HANDOFF.md) - open entries only.
3. [`../notion/BOARD.md`](../notion/BOARD.md) - what is in flight.
4. Tail of [`LEDGER.md`](LEDGER.md) - the most recent lessons.

## Write order (finishing a session)

1. Append episodes to the ledger.
2. Write or close a handoff entry if work is mid-flight.
3. Rewrite the snapshot if the "now" changed.
4. Move the card on the board ([`../notion/BOARD.md`](../notion/BOARD.md)).

The project steward procedure
([`../skills/project-steward/SKILL.md`](../skills/project-steward/SKILL.md))
reconciles drift between these records and reality.
