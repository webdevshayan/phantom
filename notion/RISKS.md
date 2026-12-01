# Risk register

Risks with likelihood, impact, mitigation, and status. New risks take the
next number and are never deleted; retired risks are marked closed with a
date. The project steward reviews this register weekly. Last updated:
2026-12-01.

| ID | Risk | Likelihood | Impact | Mitigation | Status |
| --- | --- | --- | --- | --- | --- |
| R-001 | Unsigned desktop exe triggers SmartScreen friction and scares off first-time users | high | medium | installer plus code signing (board backlog item 2) | open |
| R-002 | WebView2 runtime absent on some Windows installs, shell cannot start | medium | high | runtime presence check and first-run bootstrap guidance (board backlog item 3) | open |
| R-003 | Cross-built shader path (vkd3d instead of Microsoft fxc) misbehaves on real hardware; the related launch failure (console flash, silent exit) was fixed in PR #8 and the asset rebuilt (ledger L-006) | medium | high | acceptance test for D-001 on a real machine; headless wine route closed, blocked by the host syscall filter (handoff H-2) | open |
| R-004 | Single-collaborator concentration: knowledge dies with one session | certain | medium | protocol, ledger, and handoff records make any session replaceable; documentation-first culture | open, standing |
| R-005 | Build environment disk exhaustion breaks long builds | medium | medium | prune registry cache before long builds, keep `target/` as cache (ledger L-004) | open, standing |
| R-006 | Environment recycle purges credential-shaped paths, operations halt | observed | low | custody by path convention; restore from owner and every operation resumes (ledger L-004, [`../gortex/SECURITY.md`](../gortex/SECURITY.md)) | open, standing |

## Escalation rule

A risk whose mitigation fails twice is re-graded (likelihood or impact up)
and the escalation is recorded here; a risk that materializes becomes an
episode in [`../agent-memory/LEDGER.md`](../agent-memory/LEDGER.md) and, if
it changes a decision, an entry in [`DECISIONS.md`](DECISIONS.md).
