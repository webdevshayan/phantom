# Vocabulary warden

The gate G1 procedure: keep the repository's text in canonical vocabulary
and clean typography. The word list and the canonical terms are defined in
[`../gortex/GATES.md`](../gortex/GATES.md) (gate G1); this procedure is
how the gate gets run and how its word list evolves.

## Trigger

- Any change that touches a `.md` or `.yaml` file.
- Any review of a docs change (the review-officer re-runs this gate).
- Any new document, including PR bodies.

## Procedure

1. **Run the gate**: `bash gortex/vocab-scan.sh <directory>`. Default
   directory is the repository root.
2. **Read FAIL lines literally.** Each FAIL names the pattern and prints
   the offending lines. The fix is always a rewrite of the flagged text,
   never a footnote redefining the term locally.
3. **Rewrite using canonical vocabulary**: reference collaborators,
   engineers, operators, and tools by what they do; use the canonical
   product terms (desktop shell, space, crate `phantom-desktop`, binary
   `phantom`).
4. **Whitelist note**: the directory name `agent-memory/` is the
   owner-mandated path token and is the only sanctioned occurrence of its
   first word; the scanner filters lines containing that path. Any other
   use of the word fails.
5. **Typography**: ASCII hyphens for dashes, straight quotes, no smart
   punctuation anywhere in `.md` or `.yaml`.
6. **Re-run until PASS**, then record `G1 pass` in the PR body gate
   results.

## Amending the word list

- A pattern that false-positives three times on legitimate text is a
  scanner defect: open a PR against `gortex/vocab-scan.sh` with the
  failing examples, and mirror any word-list change in
  [`../gortex/GATES.md`](../gortex/GATES.md) gate G1.
- A new banned term enters both places in the same PR. Word-list changes
  are protocol amendments and follow the GORETEX amendment rule.
- Never weaken a pattern to make a text pass; rewrite the text.

## Done

The scan passes on the full changed tree, the PR body records the gate
result, and no flagged text was silenced by editing the scanner in the
same change that introduced it.
