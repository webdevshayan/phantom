# Custody and telemetry policy

Binding policy for credentials and for anything that phones home. Gate G2
enforces the credential half on every change; this file is the reasoning and
the incident path.

## Credential custody

1. **One home**: credentials live in the environment or in an owner-managed
   file with mode 0600, outside every git-tracked path. The repository never
   stores, receives, or proxies a credential value.
2. **One channel**: a credential travels in an Authorization header at call
   time. It never appears on a command line, in a shell history, in a log,
   in a commit message, in a PR description, in a tracked file, or inside a
   generated artifact.
3. **By reference, not by value**: tooling reads the credential from its
   location at call time. Restoring the file restores every operation; no
   code change is involved.
4. **Least scope**: the token used for repository and release operations is
   fine-grained and scoped to this repository. Broader tokens are not used
   even when available.

## Detection

Gate G2 (see [`GATES.md`](GATES.md)) runs `gortex/secret-scan.sh` over the
change: token prefixes, cloud keys, private key blocks, auth headers with
embedded values, embedded passwords, URL-embedded credentials. The scanner
is itself scanned by G2 on every run, which is safe because its patterns
are shape signatures, not material.

## Rotation and incidents

If credential-shaped material lands anywhere it must not be:

1. Rotate the credential first. A rotated credential makes the exposure
   inert; deletion alone does not.
2. Remove the material from the working tree.
3. For material already in git history, follow the provider's guidance for
   purging exposed material, then record an episode in
   [`agent-memory/LEDGER.md`](../agent-memory/LEDGER.md) with what leaked,
   where, and what was rotated. Incidents are recorded, never quiet.

## Telemetry posture

- The products ship with no telemetry and no crash upload. Nothing phones
  home on launch, on crash, or on update check.
- Crash reporting on the backlog lands only with privacy-first defaults:
  off until the user turns it on, no identifiers beyond the crash itself,
  and a documented payload.
- New dependencies are audited for phone-home behavior before they are
  added; an analytics-bearing dependency is a High review finding.
- Auto-update (backlog) checks the release feed and reports nothing.

## Why this posture

The products are local-first by design, and the operations model (raw REST
calls, no hosted pipelines, decision D-002) keeps every privileged action
auditable in this repository. A credential or a beacon would break both
halves of that: local-first products and auditable operations.
