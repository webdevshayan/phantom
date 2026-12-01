# Pre-flight ritual

Every change starts with a pre-flight declaration, written before the first
edit. It takes two minutes and it is the difference between a surgical change
and a blast radius. The declaration is plain text and goes into the branch
description, the PR body, or working notes: the point is that it exists
before work starts, not that it lives in a particular place.

## The six declarations

1. **Scope**: which files and directories this change touches, exactly.
   "Root infrastructure docs only" is a scope; that plus a stray `Cargo.toml`
   edit is a broken promise.
2. **Blast radius**: what is at risk if this change is wrong. For a docs PR:
   readers of the docs. For a build change: every consumer of the produced
   artifact. For a release: every user who downloads the asset.
3. **Off-limits**: what this change must not touch even if it seems
   convenient: app code, other branches, existing release assets, finalized
   PR descriptions.
4. **Proof**: the observable fact that will exist when the change is done,
   stated before it exists: "files visible via the contents endpoint on the
   branch plus one open PR", "binary is PE32+ and launches", "asset list
   shows the new file with the exact expected size".
5. **Rollback**: how to undo it cheaply if it turns out wrong: "close PR and
   delete branch", "revert one commit", "delete the release asset and
   re-upload".
6. **Secrets posture**: where credentials live during this change and why
   none can leak. For this repository: the token stays in the environment or
   an owner-managed 0600 file outside any git path, travels in Authorization
   headers only, and is never printed, embedded, or echoed.

## Template

```text
Pre-flight: <one-line summary>
- Scope:        <paths touched>
- Blast radius: <what is at risk>
- Off-limits:   <what must not be touched>
- Proof:        <observable done-state>
- Rollback:     <undo path>
- Secrets:      <where credentials live; why none can leak>
```

## Worked examples

**Infrastructure docs change (this repository's workspace PR):**

```text
Pre-flight: engineering workspace files
- Scope:        GORETEX.md, README.md, .gitignore, .gortex.yaml,
                gortex/, agent-memory/, notion/, skills/
- Blast radius: none: no code paths reference these files yet
- Off-limits:   apps/desktop, apps/mobile, existing release assets,
                branches mobile-native-core, any finalized PR body
- Proof:        31 files visible via the contents endpoint on the new
                branch and 1 open PR carrying exactly those files
- Rollback:     close PR, delete branch
- Secrets:      token confined to Authorization headers only
```

**Code change (omnibox suggestion ranking falls back when history is empty):**

```text
Pre-flight: omnibox suggestion ranking falls back when history is empty
- Scope:        apps/desktop/src/domain/omnibox.rs,
                apps/desktop/tests/omnibox_ranking.rs
- Blast radius: desktop shell startup path: every launch runs this code
- Off-limits:   domain/space.rs, domain/tab.rs (adjacent refactor bait),
                Cargo.toml dependency changes, the mobile crate
- Proof:        cargo test -p phantom-desktop omnibox passes including the
                new empty-history case; Windows target compiles through the
                local cross-compile pipeline
- Rollback:     revert one commit on the feature branch
- Secrets:      none needed; build uses only local toolchain caches
```

## Why pre-flight, not after-the-fact review

A reviewer can catch a wrong line; only a written pre-flight catches a wrong
direction. The declarations force the author to decide what done and safe
mean before momentum replaces judgment. When a change turns out bigger than
declared, stop, write a new pre-flight for the remainder, and keep both
declarations in the PR: the delta is information, not embarrassment.
