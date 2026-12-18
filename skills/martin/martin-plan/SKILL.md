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

Helper: `../martin-references/scripts/martin-ctl` (Rust binary built by `install.sh`; path relative to this skill's directory).

## 0. Gather deterministic context first

Run the helper before asking the model to reason about git state:

```bash
<skill-dir>/../martin-references/scripts/martin-ctl context
```

It reports repo topology, slug, base branch and source, current branch/head and `dirty`, plus the ignored run-state path. Then:

- **Base branch:** use `repos.json` when present. If missing, accept the repo's configured default branch (`repo-default`) or ask when ambiguous. Never trust `origin/HEAD`, a directory name, or `gh`'s silent default; recent merged PRs are only corroboration, not truth.
- If there are uncommitted changes, report them — do not stash or discard.
- Load `../martin-references/design-principles.md` only when a structural choice is live (interface, abstraction, layer, config, dependency) or a deferral must be recorded.
- Route intended files with `martin-ctl route --files <paths...>`; load the returned skills plus the compact `../martin-references/skill-routing.md` signals that apply. Do not read every skill up front.
- Unfamiliar repo? Load `codebase-onboarding`; use `code-explorer` only when a broad search is needed.

## 1. Read the request, not the noise

From an issue: `gh issue view <N> --repo <slug> --comments` — read the body and the comments that change requirements, constraints or decisions; note linked issues/PRs and error output. From prose: ask only for missing details that change the design.

State back briefly: symptom/expected vs actual, reproduction if any, explicit/implied acceptance criteria, affected area. If ambiguity changes the design, ask now; do not invent requirements.

## 2. Trace the real path and inventory reuse

Read the actual execution path top to bottom (not file names). Cite `file:line` only for findings that justify the diagnosis.

Name the existing elements that constrain the implementation: relevant helpers, shared types, contracts, test fixtures/factories and conventions. Do not inventory unrelated symbols — `martin-work` must search for reuse before creating a new abstraction.

## 3. Design once, minimally

Apply `design-principles.md` and `ponytail` once to the task as a whole: *does this need to exist, and what is the smallest correct change?* Run the three-question gate on any structure you propose; if no duplication exists today, do not build the abstraction. Record deferred ideas **only with a verifiable trigger**.

## 4. Classify the tier

| Tier | Criteria | Default depth |
|---|---|---|
| `high-risk` | **Direct triggers:** auth, permissions, payments, PII, security, schema/migrations, public contracts, architecture changes, multi-repo | Full plan; strict TDD; all mandatory gates; runtime auth/data/rollback evidence; security + risk-domain reviewers; manual checklist where applicable; observability/rollback line + ADR/decision notes in verify |
| `standard` | Normal feature/bug across a few files; behavior changes | Full plan with acceptance criteria; TDD; mandatory gates; runtime proof only where behavior crosses HTTP/UI; one independent reviewer + specialists only for actual risk triggers; diff coverage if available; manual only for subjective UX |
| `lite` | Docs, copy, styling, renames, trivial local fix; no high-risk trigger; small scope | Short plan; focused test/check; mandatory gates; no optional coverage/E2E/reviewers/manual unless risk appears; durable docs only if real trigger |

File count and line count (`>5 files`, `>30 lines`) are **reevaluation signals**, not automatic tiers: a rename across 8 files is still low-risk; an auth bug in 1 file is high-risk. Update the tier (and tell the user) if a new trigger appears later.

An escalation discovered during implementation/verification is reported, not silently absorbed.

## 5. Write the compact run state

Pick `target_branch` first (`fix/<ref>-<slug>` or `feat/<ref>-<slug>`), then ask `martin-ctl state --branch <target_branch>` for the ignored path `.claude/runs/<target-branch-with-__>.md` (it also adds `.claude/runs/` to the repo's local exclude). Write only this compact contract — cap **~60–80 lines**, never paste logs, diffs or full outputs (those live under `/tmp/martin-verify/<branch-slug>/`):

```markdown
# martin run — <task>
tier: lite|standard|high-risk
target_branch: fix/<ref>-<slug>
repo: <name> base=<base> initial=<short-sha>   # one line per repo; base is per repo
goal: <one sentence>
acceptance:
- <observable result>
reuse:
- <relevant helper/type/contract/fixture at file:line>
deferred:
- <pattern> ; trigger: <verifiable condition>
tasks:
- [ ] <TDD-ordered slice (for lite: concise check/step)>
risks: <what could break / rollback note if any>
```

No other artifact directory convention is invented; if the repo already uses `openspec/` or ADRs, follow it and keep the state file as the short index. `initial` is the base HEAD at plan time; `martin-work` creates `target_branch` from the fresh base in a later session.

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
