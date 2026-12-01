# Review officer

The review procedure for every pull request in this repository. The
severity ladder, finding format, and ship rule are defined in
[`../gortex/REVIEW.md`](../gortex/REVIEW.md); this procedure is the
walk-through that produces them.

## Trigger

- Any pull request before merge.
- Post-merge reviews of already-merged PRs (findings become follow-up PRs).

## Procedure

1. **Read the body first.** Problem, Solution, How to Test must all exist
   and be specific (gate G4). A missing or vague section is a High finding
   before any code is read.
2. **Check the pre-flight declarations** against the file list. Files
   outside the declared scope are scope creep: a High finding. Declared
   files missing from the diff are a broken promise: also High.
3. **Read the full diff.** Every file, every hunk. Skimming is how defects
   survive. For code: correctness on main paths, resource use, error
   handling, concurrency, and unsafe blocks get explicit attention.
4. **Re-run the cheap gates locally** on the branch: G1
   (`bash gortex/vocab-scan.sh .`) and G2 (`bash gortex/secret-scan.sh .`).
   Gate results claimed in the body are spot-checked, never trusted.
5. **Check the proof.** Whatever How to Test promises, run what can be run
   from the review position; state exactly what could not be run and why.
6. **Write findings** in the finding format: location, evidence, fix, each
   with a severity from the ladder.
7. **Publish the review** with a numbered "things to resolve" block listing
   every finding the author must address, severity attached.
8. **Verify resolutions.** Each item is resolved with evidence: fixed in
   commit X, or moot because Y. "Addressed" without evidence is not
   resolved.

## Ship rule

Zero Critical, zero High at merge time. A reviewer who argues a Critical
or High away instead of getting it fixed has not reviewed; the finding
stands until the code or the claim changes.

## Post-merge reviews

Findings on merged code become follow-up PRs, never direct edits to
`main`. A Critical finding on shipped code additionally opens a board card
the same day and, if it touches a release asset, follows the release-cut
rollback rules.

## Reviewer hygiene

- Review the change that was declared; flag the change that was not.
- Approve nothing on the strength of the author's gate claims.
- One logical change per PR: a diff carrying two changes is a finding
  ("split"), regardless of how well each is done.
