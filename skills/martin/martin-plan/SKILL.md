---
name: martin-plan
description: >
  Stage 1 of the martin workflow. Turns a request, ticket or issue into an
  approved minimal plan: classifies risk tier (lite/standard/high-risk), reads
  only relevant context, traces the real execution path, names reusable code,
  records only trigger-bearing deferrals, and stops for approval before any
  code. Use when the user gives an issue number or URL, says "plan", "planea",
  "analiza el issue N", "que habria que hacer", or invokes /martin-plan.
---

# martin-plan

Stage 1 of 4: `martin-plan` → `martin-work` → `martin-verify` → `martin-pr`.

Produce the smallest approved plan that lets a fresh session implement without redoing discovery. **Write no implementation code.**

Helper: `../martin-references/scripts/martin-ctl.py` (relative to this skill's directory; run with `python3`).

## 0. Gather deterministic context first

Run the helper before asking the model to reason about git state:

```bash
python3 <skill-dir>/../martin-references/scripts/martin-ctl.py context
```

It reports repo topology, slug, base branch and source, current branch/head and `dirty`, plus the ignored run-state path. Then:

- **Base branch:** use `repos.json` when present. If missing, accept the repo's configured default branch (`repo-default`) or ask when ambiguous. Never trust `origin/HEAD`, a directory name, or `gh`'s silent default; recent merged PRs are only corroboration, not truth.
- If there are uncommitted changes, report them — do not stash or discard.
- Load `../martin-references/design-principles.md` only when a structural choice is live (interface, abstraction, layer, config, dependency) or a deferral must be recorded.
- Route intended files with `martin-ctl.py route --files <paths...>`; load the returned skills plus the compact `../martin-references/skill-routing.md` signals that apply. Do not read every skill up front.
- Unfamiliar repo? Load `codebase-onboarding`; use `code-explorer` only when a broad search is needed.

## 1. Read the request, not the noise

From an issue: `gh issue view <N> --repo <slug> --comments` — read the body and the comments that change requirements, constraints or decisions; note linked issues/PRs and error output. From prose: ask only for missing details that change the design.

State back briefly: symptom/expected vs actual, reproduction if any, explicit/implied acceptance criteria, affected area. If ambiguity changes the design, ask now; do not invent requirements.

## 2. Trace the real path and inventory reuse

Read the actual execution path top to bottom (not file names). Cite `file:line` only for findings that justify the diagnosis.

List what already exists to reuse in the plan: helpers, shared types, constants, test fixtures/factories and conventions. If reuse is not named here, `martin-work` invents it.

## 3. Design once, minimally

Apply `design-principles.md` and `ponytail` once to the task as a whole: *does this need to exist, and what is the smallest correct change?* Run the three-question gate on any structure you propose; if no duplication exists today, do not build the abstraction. Record deferred ideas **only with a verifiable trigger**.

## 4. Classify the tier

| Tier | Criteria | Default depth |
|---|---|---|
| `lite` | Docs, copy, styling, renames, trivial local fix; 1–2 files, <30 lines; no auth, schema, payments, deps or public contract | Short plan; focused test/check; verify only affected checks; no agents/coverage/E2E/manual unless risk appears; durable docs only if real trigger |
| `standard` | Normal feature or bug across a few files; behavior changes | Full plan with acceptance criteria; TDD; project gates; runtime proof only where behavior crosses HTTP/UI; one independent reviewer + triggered specialists; diff coverage if available; manual only for subjective UX |
| `high-risk` | Auth, permissions, payments, personal data, schema/migrations, security, public contracts, architecture, multi-repo or >5 files | Full plan; strict TDD; full gates; runtime auth/data/rollback evidence; security + relevant reviewers; manual checklist where applicable; ADR/rollback notes in verify; post-deploy checks outside this workflow |

An escalation discovered during implementation/verification is reported, not silently absorbed.

## 5. Write the compact run state

Ask `martin-ctl.py state` for the ignored path (`.claude/runs/<branch-slug>.md`; it also adds `.claude/runs/` to the repo's local exclude when needed). Write only this contract — it is the handoff between fresh sessions:

```markdown
# martin run — <task>
tier: lite|standard|high-risk
branch: <type>/<slug>
repos: <name>=<base>@<head>
goal: <one sentence>
acceptance:
- <observable result>
reuse:
- <helper/type/fixture at file:line>
deferred:
- <pattern> ; trigger: <verifiable condition>
tasks:
- [ ] <TDD-ordered slice (for lite: concise check/step)>
risks: <what could break / rollback note if any>
```

No other artifact directory convention is invented; if the repo already uses `openspec/` or ADRs, follow it and keep the state file as the short index.

## 6. Present and STOP

Show a compact summary:

```text
TIER: <lite|standard|high-risk>
CONTEXT: <repos, base + source, proposed branch>
DIAGNOSIS: <findings with citations>
REUSE: <existing helpers/fixtures>
DEFERRED: <only trigger-bearing items>
SKILLS: <loaded from routing>
PLAN: <ordered slices / checks>
OPEN QUESTIONS: <or none>
```

Then state the branch name per repo and the base with its source. **Hard gate: wait for approval. Do not start `martin-work`.** Hand off with: start a fresh session and run `/martin-work <state-file>`.

## Optional: read-only production context

Only when the design genuinely depends on real data shape/volume. Credentials come from `.env` and are never written into skills, reports or commits. **`SELECT` only** — no writes/DDL/grants. Make it enforced: `PGOPTIONS='-c default_transaction_read_only=on'` — and always `LIMIT` exploratory queries. If a write would help, say so and let the user run it.
