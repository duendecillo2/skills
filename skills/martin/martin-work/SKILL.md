---
name: martin-work
description: >
  Stage 2 of the martin workflow. Implements an approved plan test-first:
  branches off the verified base, writes the failing test before the code,
  keeps each change at the smallest correct size, and routes to the catalog's
  stack skills for the code it is about to write. Keeps the user in control
  with frequent check-ins and never pushes. Works in any project, single-repo
  or multi-repo. Use after a plan is approved, or when the user says
  "implementa", "empeza a trabajar", "implement this", or invokes /martin-work.
---

# martin-work

Stage 2 of 5. Implement an **already approved** plan. If no plan was approved, run `martin-plan` first — this stage does not design.

## 0. Load the shared references

- `../martin-references/skill-routing.md` — load the stack skills **before** writing, not after review
- `../martin-references/design-principles.md` — the gate applies to every abstraction you are tempted to add mid-flight

## 1. Confirm the base, then branch

The base branch comes from the registry when one exists, otherwise from what recent merged PRs actually targeted:

```bash
gh pr list --repo <slug> --state merged --limit 8 --json baseRefName -q '.[].baseRefName' | sort | uniq -c
```

`origin/HEAD` is a stale local cache that can point at a branch thousands of commits behind where the team actually works. Do not use it. A directory name is also not always its repo name — `gh` needs the slug.

Check the tree is clean first. **If there are uncommitted changes, stop and ask** — never stash or discard someone's work silently.

```bash
git -C <dir> fetch origin
git -C <dir> checkout <base>
git -C <dir> pull --ff-only origin <base>
git -C <dir> checkout -b <type>/<ref>-<slug>
```

Branch naming: `fix/1500-blast-messages`, `feat/1507-landing-merge-tags`.

- `fix/` for defects, `feat/` for features
- the issue number with **no `#`** — `#` starts a comment in bash
- short kebab-case description
- when work spans repos, the **same branch name in every repo**
- no issue tracker? Use a short descriptive slug: `fix/duplicate-invoice-emails`

## 2. Route before you write

For each task, walk the routing table against what the task touches, and load the skills it names. Writing a Nest controller without having read `nestjs-patterns`, or a migration without `database-migrations`, is the failure this table exists to prevent.

State which skills you loaded. If a signal fires but the skill would not help here, say so in one line and move on.

## 3. Implement test-first

### Defects (`fix/`)

1. Write a test that **reproduces the reported bug**. Run it. It must **fail, and fail for the reported reason** — a test that passes immediately means you have not reproduced the issue. Say so and re-read the request.
2. Show the user the failing output before fixing anything.
3. Fix the **root cause**, not the symptom. Route to `systematic-debugging` or `diagnosing-bugs` when the cause is not obvious — guessing at a fix and re-running is not debugging.
4. The test passes. Run the rest of the suite for regressions.

### Features (`feat/`)

Per task in the approved plan: failing test -> minimal implementation -> green -> refactor with tests still green. Commit at each green point.

Do not start the next task while the current one is red.

## 4. Keep each change the smallest correct one

The plan set the shape. While implementing, the pressure to add structure shows up anyway — a helper "while we're here", an interface because there might be a second provider, a config value that has never varied.

Every one of those goes through the gate in `design-principles.md`: what does it remove that exists **today**? No answer, no abstraction. Write the duplicated line and note it.

**Run the laziness gate at every green point**, before commit. This is the single most-leveraged habit of this workflow. Re-load `ponytail` for each task and ask:

- *Did the task actually need this structure?* If not, delete before commit.
- *Did I re-implement something the standard library or framework already gives?* Replace.
- *Did I add a new dependency for one function?* Inline it instead.
- *Is anything in the diff satisfying a diagram rather than removing a dependency?* Cut it.

A lazy check that finds nothing is still worth running — over-engineering has to win three times in a row to justify itself, so the cost of catching one is high and the cost of the check itself is low. `ponytail-review` and `code-simplifier` are the diff-level passes for this same pressure, used in `martin-verify` and `martin-pr`.

Conversely, when the diagnosis from stage 1 named a real problem — duplication at three call sites, a swallowed error, a leaked concrete driver — fix it as part of the task it belongs to, and say which principle it resolved.

## 5. Keep the user in control

This is a collaboration, not a batch job. Throughout:

- Explain what you are about to touch and why, before touching it
- When two designs are defensible, present `OPTIONS: A/B/C` with a recommendation — do not silently pick
- Report surprises immediately: dead code, an unrelated bug, a wrong assumption in the plan
- Never expand scope on your own. A discovered problem gets **reported**, not opportunistically fixed
- Never silently deviate from the approved plan. If the plan is wrong, stop and say so

These need explicit confirmation before you touch them: **database schema, migrations, API contracts, authentication, authorization, payment logic, production config, dependency changes, deletions, and broad refactors.**

## 6. Commits

Conventional commits:

```
<type>: <description>
```

`feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `perf`, `ci`. Follow the repo's existing convention where it differs. Route to `git-workflow` for branching and history questions.

Commit at each green point — a green commit is a place the user can return to.

## 7. Hand off — do not push

When the plan's tasks are green locally, **stop. Do not `git push`.**

Report per repo: what changed, which skills you loaded, which design notes you acted on and which you deferred. Then hand off to `martin-verify`. Pushing is gated in `martin-pr`, after verification passes.
