# Handoff board

The mid-work swap file: when a session stops before its task is done, it
writes an entry here so the next session continues without reading any
transcript. Entries carry status (OPEN, CLOSED) and are never deleted; a
closed entry is marked and kept as history.

---

## H-1: Engineering workspace landing (CLOSED)
*2026-11-30, closed 2026-12-01, session: project steward*

- **Outcome:** landed through the engineering workspace change on branch
  `docs/engineering-workspace`: 31 root-level files in 31 atomic commits
  authored as webdevshayan (email webdevshayan@gmail.com). The set: the
  protocol root plus repository readme and ignores, the gortex mechanics
  (pre-flight, gates, review ritual, custody and telemetry policy, build
  reference, vocabulary and credential scan tools), the memory area
  (ledger, this board, snapshot, record formats), the management hub
  (board, roadmap, milestone tracker, risk register, metric definitions,
  decisions, hub ritual), and the procedures tree (index, six procedures,
  two checklists).
- **Proof:** the landing pull request carries exactly those 31 files; the
  merge commit is the closure evidence for this entry.
- **Note:** the credential restored from the owner on 2026-12-01 after the
  2026-11-30 recycle purge; custody by path convention meant zero tooling
  changes to resume (ledger L-004).

## H-2: Headless verification of the desktop artifact (OPEN)
*2026-11-30, session: project steward*

- **Done:** artifact verified locally: `phantom-desktop-0.1.0.exe`,
  13,922,304 bytes, SHA-256
  `5d555597be4696fbc30eef819aa69e445097de1670c7947fa52605d30852a5fa`
  (matches the recorded value, ledger L-005). Gortex tool v0.64.11
  installed and checksum-verified for the graph side of pre-flight.
- **Attempted:** the wine route (wine + virtual framebuffer + screenshot).
  Blocked at package install, not at the binary: `apt-get install wine
  scrot` fails with permission denied on the dpkg locks (uid 1001, sudo
  requires a password, none available). Exact errors:
  `E: Unable to lock directory /var/lib/apt/lists/`,
  `E: Could not open lock file /var/lib/dpkg/lock-frontend (13: Permission
  denied)`.
- **Next:** either (a) owner-side launch on a real Windows machine, which
  remains the acceptance test for decision D-001, or (b) rerun this check
  from an environment with package-install rights:
  install wine and scrot, then `xvfb-run wine <exe>`, capture with `scrot`,
  and record the findings here either way.
- **Blockers:** environment permissions (no root).
