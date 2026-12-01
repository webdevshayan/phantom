# Release cut checklist

The short form of [`SKILL.md`](SKILL.md). In order, no skipping.

- [ ] Build proof exists: artifact produced locally, byte size and SHA-256 recorded (G3).
- [ ] Asset name matches `phantom-<area>-<semver>.<ext>`.
- [ ] Release notes drafted: what shipped, what is verified, what is not.
- [ ] Release fetched by tag or created for the tag.
- [ ] Asset uploaded to the uploads endpoint, octet-stream body.
- [ ] Assets list verified: exact name, expected byte size, state `uploaded`.
- [ ] Partial or wrongly named asset deleted and re-uploaded, none left behind.
- [ ] Digests and verification sentence written into the release notes.
- [ ] Board: Done card added with proof.
- [ ] Milestones: evidence column updated if a criterion closed.
- [ ] Decisions: entry added if the cut required a choice.
