# Review ritual

Every pull request is reviewed before it merges, and the review has a fixed
shape so findings are comparable across changes. This file defines the
ritual; the step-by-step procedure lives in
[`skills/review-officer/SKILL.md`](../skills/review-officer/SKILL.md).

## Inputs

- The pull request diff and the file list, read in full. Skimming the diff is
  how defects survive.
- The pre-flight declarations from the PR body. Findings are judged against
  the declared scope, blast radius, and proof, not against the reviewer's
  assumptions about them.
- The gates. Gate results claimed in the body are spot-checked, not trusted.

## Severity ladder

| Level | Meaning | Ship rule |
| --- | --- | --- |
| Critical | Correctness or security defect: data loss, credential exposure, broken build, wrong behavior on a main path | Must not merge. Blocks unconditionally. |
| High | Must fix before merge: a performance trap, a missing proof, a gate claim that does not hold, scope creep past the pre-flight | Must not merge until fixed. |
| Medium | Should fix now; a follow-up card is acceptable if the fix is mechanical and tracked | Merge allowed with a tracking card on the board. |
| Low | Polish: wording, naming, ordering | Merge allowed, note it. |
| Info | Context the author or next reader benefits from | No action required. |

**Ship rule: zero Critical and zero High findings at merge time.** A Critical
or High that is argued away instead of fixed is still open.

## Finding format

Every finding states three things, tied to a file and line where possible:

1. **Location**: file, line, symbol.
2. **Evidence**: what is wrong, quoted or quoted-by-behavior, not asserted.
3. **Fix**: the concrete change that resolves it, not "consider improving".

## Things to resolve

The review closes with a "things to resolve" block: the numbered list of
findings the author must address before merge, each with its severity. When
every item is resolved, the resolution is stated per item (fixed in commit
X, or moot because Y), never left implied.

## Post-merge reviews

A merged PR can still be reviewed; history stays honest that way. Findings
on merged code land as follow-up PRs, never as direct edits to `main`, and
Critical findings on shipped code also open a board card the same day.

## Reviewer hygiene

- Review the change that was declared, and flag the change that was not.
- Do not approve on the strength of the author's gate claims; re-run the
  cheap gates (G1, G2) yourself.
- One logical change per PR: if the diff carries two, split is a finding.
