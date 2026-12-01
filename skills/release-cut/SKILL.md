# Release cut

The procedure for cutting or amending a GitHub release. Gate G5 governs;
this procedure satisfies it. Build technique lives with the
artifact-captain procedure; this one owns the release surface.

## Trigger

- A version is ready to ship.
- An existing release needs an asset amended, replaced, or its notes
  corrected.

## Preconditions

- Build proof exists (gate G3): the artifact was produced locally, its byte
  size and SHA-256 are recorded.
- Version and asset name decided: `phantom-<area>-<semver>.<ext>`.
- Notes drafted: what shipped, what is verified, what is not. Honesty rule
  from decision D-001: a cross-built binary says "verification pending"
  until a real machine says otherwise.

## Procedure

1. **Find or cut the release.** Fetch by tag (`GET /releases/tags/<tag>`)
   or create the release for the tag. Draft releases are cut the same way
   with the draft flag.
2. **Upload the asset.** `POST https://uploads.github.com/<repo>/releases/<id>/assets?name=<name>`
   with `Content-Type: application/octet-stream` and the bytes as the body.
   One upload attempt; on failure, report the exact status and body, retry
   once after checking the asset list for a partial object, then stop and
   record the blocker.
3. **Verify through the API.** The assets list must show: exact name,
   expected byte size, state `uploaded`. A partial or wrongly named asset
   is deleted and re-uploaded, never left in place.
4. **Record the digest.** Byte size and SHA-256 go into the release notes,
   with the verification status sentence.
5. **Update the hub.** Board: Done card with proof. Milestones: evidence
   column if a criterion closed. Decisions: entry if the cut required a
   choice (for example, amending instead of re-cutting).

## Rollback

- Wrong asset: delete the asset, re-upload the correct one. The release
  stays; gate G5 step 3 re-runs.
- Wrong release cut before anyone downloaded it: delete the release and the
  tag, re-cut. After downloads exist: never delete; publish a corrected
  release and mark the old one superseded in its notes.

## Done

The assets list shows every artifact with name, size, and `uploaded`
state; the notes carry the digests and the verification sentence; the hub
is updated. Anything less is not a cut, it is an attempt.
