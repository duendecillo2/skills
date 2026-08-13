---
name: afrus-work
description: >
  Stage 2 of the afrus issue workflow. Syncs the correct base branch from the
  registry, creates issue branches in each affected repo, and implements the
  approved plan test-first. Keeps the user in control with frequent check-ins.
  Use after a plan is approved, or when the user says "implementa", "empeza a
  trabajar el issue N", or invokes /afrus-work. Only applies inside the
  multi-repo workspace with a .claude/repos.json registry.
---

# afrus-work

Stage 2 of 4. Implement an **already approved** plan. If no plan was approved, run `afrus-plan` first.

## 0. Read the registry

`.claude/repos.json` gives slug, base branch and gates per repo. Read it. Never assume `main`.

Bases are often per-org (`<org-a>/*` -> one branch, `<org-b>/*` -> another), with per-repo exceptions where a repo never migrated. The registry's `_base_rule` records the rule and every exception, so new repos can be defaulted without guessing.

`origin/HEAD` is a stale local cache and disagrees with reality often enough to be untrustworthy — it can point at a branch thousands of commits behind while the team works elsewhere. The authoritative check is what recent merged PRs actually targeted:

```bash
gh pr list --repo <slug> --state merged --limit 8 --json baseRefName -q '.[].baseRefName' | sort | uniq -c
```

Also: a working directory name is not always its repo name. `gh` needs the slug from the registry, not the folder name.

## 1. Sync and branch, per affected repo

Check the tree is clean first. If there are uncommitted changes, stop and ask — never stash or discard someone's work silently.

```bash
git -C <dir> fetch origin
git -C <dir> checkout <base>
git -C <dir> pull --ff-only origin <base>
git -C <dir> checkout -b <type>/<issue>-<slug>
```

Branch naming: `fix/1500-blast-messages`, `feat/1507-landing-merge-tags`.

- `fix/` for defects, `feat/` for features
- issue number, **no `#`** — no repo here uses it and `#` starts a comment in bash
- short kebab-case description
- when an issue spans repos, use the **same branch name in every repo**

## 2. Implement test-first

### Defects (`fix/`)

1. Write a test that **reproduces the reported bug**. Run it. It must **fail**, and fail for the reported reason — a test that passes immediately means you have not reproduced the issue. Say so and re-read the issue.
2. Show the user the failing output before fixing.
3. Fix the root cause, not the symptom.
4. The test now passes. Run the rest of the suite for regressions.

### Features (`feat/`)

Per task in the approved plan: failing test -> minimal implementation -> green -> refactor with tests still green. Small commits at each green point.

Do not move to the next task while the current one is red.

## 3. Keep the user in control

This is a collaboration, not a batch job. Throughout:

- Explain what you are about to touch and why, before touching it
- Ask when the issue is ambiguous or two designs are defensible — present `OPTIONS: A/B/C` with a recommendation, per `CLAUDE.md`
- Report surprises immediately: dead code, an unrelated bug, a wrong assumption in the plan
- Never expand scope on your own. A discovered problem gets **reported**, not opportunistically fixed
- Never silently deviate from the approved plan. If the plan is wrong, stop and say so

Per `CLAUDE.md`, these need explicit confirmation before you touch them: DB schema, migrations, API contracts, auth, payment logic, production config, dependencies, deletions, broad refactors.

## 4. Migrations

Where a backend has several data sources, migrations are generated per source (`migration:<source>:create`). Creating one is a protected change — confirm first, and never run `migration:run` against production.

## 5. Commits

Conventional commits, per the user's global rule:

```
<type>: <description>
```

`feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `perf`, `ci`. No attribution trailers — disabled globally.

## 6. Hand off — do not push

When the plan's tasks are green locally, **stop**. Do not `git push`.

Report what changed per repo and hand off to `afrus-verify`. Pushing is gated in `afrus-pr`, after verification passes.
