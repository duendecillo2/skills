---
name: afrus-plan
description: >
  Stage 1 of the afrus issue workflow. Reads a GitHub issue exhaustively,
  analyzes the affected code, optionally queries production read-only for
  context, and produces an OpenSpec change proposal with a TDD-ordered task
  list. Stops for approval before any code is written. Use when the user gives
  an issue number or URL, says "plan issue N", "analiza el issue N", or invokes
  /afrus-plan. Requires a multi-repo workspace with a .claude/repos.json registry.
---

# afrus-plan

Stage 1 of 4: `afrus-plan` -> `afrus-work` -> `afrus-verify` -> `afrus-pr`.

Produce a plan the user approves. **Write no implementation code in this stage.**

## 0. Preconditions

Confirm the working directory is a multi-repo workspace carrying `.claude/repos.json`. If it is not, stop and say so.

Read `.claude/repos.json` before anything else. It is the source of truth for repo slug, base branch, verify gates and per-repo traps. Never hand-name a base branch or a build command.

## 1. Read the issue exhaustively

Determine which repo hosts the issue. Issues are per-repo. If the user did not say, ask — do not guess.

```bash
gh issue view <N> --repo <slug> --comments
```

Read every comment, not just the body. Follow linked issues and PRs. Note attached screenshots and error output.

Extract and state back:
- the reported symptom, verbatim where it matters
- expected vs actual behavior
- reproduction steps, if given
- acceptance criteria, explicit or implied
- which repos are likely affected (often more than one: backend + frontend)

If the issue is ambiguous on a point that changes the design, ask now. Do not invent requirements.

## 2. Analyze the code

Trace the real execution path, top to bottom, before proposing anything. Read the actual files — do not reason from file names.

State findings using the repo's own vocabulary and cite `file:line`.

## 3. Production context (optional, read-only)

Only when the issue genuinely needs real data shape or volume to design correctly.

Credentials come from the workspace root `.env` (`DATABASE_*` and friends). Never inline a connection string into a skill, a script, or a commit.

**Read-only. `SELECT` only.** Never `INSERT`, `UPDATE`, `DELETE`, `ALTER`, `DROP`, `TRUNCATE`, `CREATE`, or `GRANT` against any production host. There is no technical guard on this — the discipline is yours to keep. If a write would genuinely help, say so and let the user run it.

To make that a real guarantee rather than an intention, connect through a wrapper that sets `PGOPTIONS='-c default_transaction_read_only=on'`, so writes fail at the server instead of relying on compliance.

Not every host is reachable from a dev machine — warehouse/analytics replicas are often firewalled off. Record which are reachable in the registry notes rather than rediscovering it by timing out every time.

Always `LIMIT` exploratory queries.

## 4. Write the OpenSpec change

Where a repo already carries `openspec/specs/` and `openspec/changes/`, follow it. OpenSpec here is a directory convention rather than a CLI, so read the shape of existing entries in that repo before inventing your own.

Create `openspec/changes/<short-slug>/` in the affected repo, matching the structure siblings use.

The change must state:
- **Why** — the problem, tied to the issue
- **What changes** — behavior deltas, not implementation detail
- **Spec deltas** — which `openspec/specs/<capability>/` are added or amended
- **Tasks** — TDD order: the failing test comes before the code that satisfies it

## 5. Design constraints

Follow the conventions already in the repo:
- **Nest repos** — module / controller / service / repository layering; DI over direct instantiation; DTO validation at the boundary
- **Vue repos** — Composition API; extract shared logic to composables; keep components presentational where practical
- **Go repos** — explicit error returns, no panics across package boundaries

On design vocabulary: SOLID, GoF and GRASP are available when they *remove* duplication or complexity that exists in the code today. Never introduce a pattern speculatively — an abstraction with one implementation is worse than the duplication it replaces. Prefer the smallest correct change, per `CLAUDE.md`. The repo has `ponytail-review` installed for exactly this reason.

Reject in review: speculative interfaces, indirection with one caller, config for values that never vary, wrappers that only forward.

## 6. Present and STOP

Output, using the `CLAUDE.md` inspection format:

```text
INSPECTED:
FLOW:
ISSUE:
MINIMAL FIX:
CONFIRMATION REQUIRED: yes
```

Then state explicitly:
- repos affected, with the base branch each will fork from (quote it from `repos.json`)
- proposed branch name per repo
- the TDD task order
- open questions

**This is a hard gate. Stop and wait for approval. Do not start `afrus-work` on your own.**
