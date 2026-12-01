# Procedures index

A procedure (a skill) is a fixed, step-by-step way to do a recurring piece
of work. Procedures reference the gates in
[`../gortex/GATES.md`](../gortex/GATES.md); a gate is a blocking check, a
procedure is the walk-through that satisfies it.

| Procedure | Run it when |
| --- | --- |
| [`project-steward/SKILL.md`](project-steward/SKILL.md) | Starting or ending any work session; the weekly drift pass; any "what is in flight" question |
| [`release-cut/SKILL.md`](release-cut/SKILL.md) | Cutting or amending any release |
| [`repo-cartographer/SKILL.md`](repo-cartographer/SKILL.md) | Before any non-trivial change, to produce the pre-flight declarations |
| [`review-officer/SKILL.md`](review-officer/SKILL.md) | Reviewing any pull request, open or merged |
| [`artifact-captain/SKILL.md`](artifact-captain/SKILL.md) | Building and attaching a release artifact |
| [`vocab-warden/SKILL.md`](vocab-warden/SKILL.md) | Writing or reviewing any docs or text change (gate G1) |

## Rules of use

1. Run the procedure as written. If a step does not fit, that is a finding:
   record it and amend the procedure through a PR, do not wing it silently.
2. Every procedure ends with a report that states proof: file paths, API
   responses, hashes, or the exact error that blocked completion.
3. Procedures may call each other (release-cut calls artifact-captain;
   project-steward calls vocab-warden); loops are not allowed.
4. Each procedure owns its checklist file where one exists; the checklist is
   the short form, the SKILL file is the law.
