# skills

Agent skills for **Claude Code** and **OpenCode**, in one place.

Both tools read the same format — a directory containing a `SKILL.md` — so one repo installs to either or both.

| Collection | Skills | Source | License |
|---|--:|---|---|
| `ecc` | 281 | [affaan-m/ECC](https://github.com/affaan-m/ECC) | MIT |
| `ponytail` | 6 | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | MIT |
| `afrus` | 4 | this repo | MIT |

## Install

```bash
git clone https://github.com/duendecillo2/skills.git
cd skills
./install.sh
```

That symlinks every collection into whichever tools it finds, so a later `git pull` updates all of them at once.

```bash
./install.sh --list              # collections and counts
./install.sh --dry-run           # show what would happen, write nothing
./install.sh afrus ponytail      # only these collections
./install.sh --claude ecc        # only Claude Code, only ecc
./install.sh --opencode          # only OpenCode
./install.sh --copy              # copy instead of symlink
```

Skills that this repo did not install are **never overwritten** — they're reported as skipped. Delete them by hand if you want this repo to own them.

### Where they go

| Tool | Directory |
|---|---|
| Claude Code | `~/.claude/skills/<name>/SKILL.md` |
| OpenCode | `~/.config/opencode/skill/<name>/SKILL.md` |

> **`~/.opencode/` is not OpenCode's config directory.** It's where the ECC plugin installs itself, and it's a common thing to get wrong. OpenCode's global config lives under `~/.config/opencode/`.

### Verifying

Claude Code hot-loads skills — no restart needed.

OpenCode ships a command that reports every skill it can see, and where it resolved each one from:

```bash
opencode debug skill                 # full JSON, includes a "location" per skill
opencode debug paths                 # confirms the config dir it is actually using
```

## Collections

### `ecc` — 281 skills

Everything Claude Code, by [Affaan Mustafa](https://github.com/affaan-m/ECC). Language and framework patterns (TypeScript, Python, Go, Rust, Swift, Kotlin, C++, .NET), TDD workflows, verification loops, code review, agent harness construction. Vendored at repo version 2.1.0; file issues upstream.

### `ponytail` — 6 skills

The lazy senior dev, by [DietrichGebert](https://github.com/DietrichGebert/ponytail). Forces the simplest solution that actually works: question whether the task needs to exist (YAGNI), reach for the standard library before custom code, one line before fifty.

`ponytail`, `ponytail-review`, `ponytail-audit`, `ponytail-debt`, `ponytail-gain`, `ponytail-help`.

---

## `afrus` — a four-stage issue workflow

Built for **multi-repo workspaces**, where a single issue routinely spans a backend and a frontend that live in different repos, under different orgs, with different base branches and different verify commands.

```
/afrus-plan  ──▶  /afrus-work  ──▶  /afrus-verify  ──▶  /afrus-pr
     │                 │                  │                 │
   approve          no push          user tests        push + PR
   the plan                          it manually       (2 gates)
```

The stages are separate skills, not one pipeline, so you can re-enter at any point. Review feedback usually means going back to `afrus-work` and then `afrus-verify` — without redoing the planning.

### Why it's built this way

Two ideas do most of the work:

**1. Repo knowledge is data, not prose.** A checklist that says "run test, build and lint" gets *partially* executed — the model runs what it remembers and quietly skips the rest. A `repos.json` registry plus a `verify.sh` driver either runs or fails loudly. Base branches, verify commands and per-repo traps live in the registry; the skills just read it.

**2. The human holds the trigger.** Three hard approval gates: after the plan, before `git push`, before opening the PR. Nothing outward-facing happens without an explicit yes.

### `afrus-plan` — understand before touching anything

**Triggers:** an issue number or URL, "plan issue 1500", "analiza el issue N", `/afrus-plan`

Reads the issue *exhaustively* — every comment, not just the body, plus linked issues and PRs. Then traces the real execution path in the code rather than reasoning from file names, and states findings with `file:line` citations.

Optionally queries production **read-only** when the design genuinely depends on real data shape or volume. `SELECT` only, credentials from `.env`, and it recommends connecting through `PGOPTIONS='-c default_transaction_read_only=on'` so writes fail at the server instead of relying on good intentions.

Produces an OpenSpec change under `openspec/changes/<slug>/` stating why, what changes, spec deltas, and a task list in **TDD order** — the failing test before the code that satisfies it.

On design vocabulary, it's deliberately restrained: SOLID/GoF/GRASP are available *when they remove duplication that exists today*, never speculatively. An abstraction with one implementation is worse than the duplication it replaced.

**Ends by stopping.** Writes no implementation code.

### `afrus-work` — implement, test-first, in the open

**Triggers:** "implementa", "empeza a trabajar el issue N", `/afrus-work`

Syncs the base branch **from the registry** and creates branches like `fix/1500-blast-messages` or `feat/1507-landing-merge-tags`. No `#` in the name — it's a comment character in bash. When an issue spans repos, the same branch name is used in each.

Defects and features open differently:

- **`fix/`** — first write a test that reproduces the bug. It must **fail, and fail for the reported reason**. A test that passes immediately means you haven't reproduced the issue. The failing output gets shown before anything is fixed.
- **`feat/`** — per task: failing test → minimal implementation → green → refactor, committing at each green point.

Throughout, it explains what it's about to touch before touching it, presents `OPTIONS: A/B/C` with a recommendation when two designs are defensible, and reports surprises rather than opportunistically fixing them. Schema, migrations, API contracts, auth, payments and dependencies need explicit confirmation.

**Does not push.**

### `afrus-verify` — prove it works

**Triggers:** "verifica", "corre los tests", `/afrus-verify`

Runs `./.claude/verify.sh`, which reads the registry and executes build → test → lint per repo, failing fast. Four kinds of verification:

- **Gates** — never substitute ad-hoc commands; the registry exists because the real commands have traps
- **i18n** — scoped per-feature locale completeness, not a global check (see below)
- **Local API** — real `curl` calls against a running service, saved verbatim for the PR
- **Local UI** — Playwright drives the actual flow and captures a screenshot

Then it hands you a numbered **manual checklist** — exact URL, login, steps, expected result — and waits. Playwright is not a substitute for your own eyes; a change isn't verified until you've seen it work.

Credentials come from `$TEST_USER` / `$TEST_PASS` in `.env`. Never inline a working login into a skill file.

### `afrus-pr` — two gates, then ship

**Triggers:** "hace el PR", "abri el pull request", `/afrus-pr`

Re-runs the gates from scratch — work drifts, and stage 3's output is not evidence about stage 4. Runs the review agents (`code-reviewer`, `vue-reviewer`, `security-reviewer`, `test-coverage`, plus whatever the stack calls for), fixes CRITICAL and HIGH, and reports MEDIUM/LOW in the PR rather than dropping them. Archives the OpenSpec change so `changes/` doesn't grow forever.

Then it **asks before pushing**, and **asks again before opening the PR**. Finishing a push is not permission to open a PR.

The PR body is structured:

```markdown
cc @<reviewer>

## What was done? (changes)
## Why was it done?
Closes #<N>
## Tested Locally
   API: the actual curl calls and observed status codes
   UI:  the Playwright flow and screenshots
## Findings
## Open questions
```

Base branch comes from the registry, never from `gh`'s default. Multi-repo PRs cross-link each other.

### The registry

Both a template and a working gate driver are in [`examples/multi-repo-registry/`](examples/multi-repo-registry/):

```bash
cp examples/multi-repo-registry/repos.example.json  <workspace>/.claude/repos.json
cp examples/multi-repo-registry/verify.sh           <workspace>/.claude/verify.sh
# edit repos.json for your repos, then:
./.claude/verify.sh --list          # what's registered
./.claude/verify.sh                 # auto-selects repos off base or dirty
./.claude/verify.sh api-service     # explicit
./.claude/verify.sh --coverage api-service
```

Each repo records its slug, base branch, install command, verify gates, coverage command, i18n path, and notes.

The traps encoded in the template are real ones, and they're the reason the registry exists at all:

| Trap | Why it bites |
|---|---|
| `lint` with `--fix` baked in | **Mutates the tree.** A gate must not rewrite the code it's judging. |
| Bare `vitest` / `jest --watch` | **Watch mode.** Hangs forever in a non-tty. Gates need `vitest run`. |
| `origin/HEAD` | A stale local cache, regularly wrong. The authoritative base is what recent merged PRs targeted: `gh pr list --state merged --json baseRefName`. |
| A repo with no linter | Must record a visible SKIP. "Nothing ran" is not "everything passed". |
| A repo with no gates at all | `verify.sh` exits **non-zero** rather than printing a false pass. |
| Directory name ≠ repo name | `gh` needs the slug, not the folder. |

### Adapting it to your own project

The skills are written against the registry, not against any specific company's repos — the names in the template are placeholders. To adopt them:

1. Copy `repos.json` and `verify.sh` into your workspace's `.claude/`
2. Fill in your repos; confirm each base branch with `gh pr list --state merged --json baseRefName`
3. Adjust the PR template's `cc @<reviewer>` and section headings to your team's convention
4. Point `$TEST_USER` / `$TEST_PASS` at a test account in your `.env`

If your team doesn't use OpenSpec, drop step 4 of `afrus-plan` and keep the rest — the TDD ordering and the gates are independent of it.

---

## Writing your own

A skill is a directory with a `SKILL.md` and YAML frontmatter:

```markdown
---
name: my-skill
description: >
  What it does, and the phrases that should trigger it. This is the only part
  the model sees when deciding whether to load the skill, so make it specific.
---

# my-skill

Instructions here.
```

Drop it in `skills/<collection>/<name>/` and re-run `./install.sh`.

## Licenses

This repo is MIT. The vendored collections keep their upstream MIT licenses, preserved in [`licenses/`](licenses/):

- [`licenses/ECC-LICENSE`](licenses/ECC-LICENSE) — Copyright (c) 2026 Affaan Mustafa
- [`licenses/PONYTAIL-LICENSE`](licenses/PONYTAIL-LICENSE) — Copyright (c) 2026 DietrichGebert

All credit for `ecc` and `ponytail` goes to their authors. This repo bundles them for easier installation across two tools.
