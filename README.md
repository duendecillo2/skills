# skills

Agent skills for **Claude Code**, **OpenCode**, **Codex** and **GitHub Copilot**, in one place.

All four read the same format — a directory containing a `SKILL.md` — so one repo installs to any or all of them.

| Collection | Skills | Agents | Source | License |
|---|--:|--:|---|---|
| `ecc` | 281 | 68 | [affaan-m/ECC](https://github.com/affaan-m/ECC) | MIT |
| `ponytail` | 6 | — | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | MIT |
| `addyosmani` | 24 | — | [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) | MIT |
| `vercel` | 1 | — | [vercel-labs/skills](https://github.com/vercel-labs/skills) | MIT |
| `anthropic` | 19 | — | [anthropics/skills](https://github.com/anthropics/skills) | **none** |
| `superpowers` | 13 | — | [obra/superpowers](https://github.com/obra/superpowers) | MIT |
| `karpathy` | 1 | — | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | MIT (README only) |
| `mattpocock` | 29 | — | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT |
| `uiux-pro-max` | 6 | — | [nextlevelbuilder/ui-ux-pro-max-skill](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | MIT |
| `caveman` | 20 | — | [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) | MIT (`skills/` only) |
| `taste` | 13 | — | [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) | MIT |
| `i-have-adhd` | 1 | — | [ayghri/i-have-adhd](https://github.com/ayghri/i-have-adhd) | MIT |
| `awesome-claude-skills` | 15 | — | [ComposioHQ/awesome-claude-skills](https://github.com/ComposioHQ/awesome-claude-skills) | Apache-2.0 (README only) |
| `afrus` | 4 | — | this repo | MIT |

## Install

Requires `bash` and `git`. `python3` is optional but needed to convert agents for OpenCode — without it, everything else still installs and OpenCode's agent step is skipped with a note.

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
./install.sh --codex vercel      # only Codex, only vercel
./install.sh --copilot vercel    # only GitHub Copilot, only vercel
./install.sh --no-agents         # skills only, leave subagents alone
./install.sh --copy              # copy instead of symlink
```

Skills that this repo did not install are **never overwritten** — they're reported as skipped. Delete them by hand if you want this repo to own them.

### Where they go

| Tool | Directory |
|---|---|
| Claude Code | `~/.claude/skills/<name>/SKILL.md` |
| OpenCode | `~/.config/opencode/skill/<name>/SKILL.md` |
| Codex | `~/.codex/skills/<name>/SKILL.md` — `$CODEX_HOME/skills` if that variable is set |
| GitHub Copilot | `~/.copilot/skills/<name>/SKILL.md` (personal skills, shared across projects) |

Agents land elsewhere and do not go to all four — see [Agents](#agents).

> **`~/.opencode/` is not OpenCode's config directory.** It's where the ECC plugin installs itself, and it's a common thing to get wrong. OpenCode's global config lives under `~/.config/opencode/`.

### Verifying

Claude Code hot-loads skills — no restart needed.

OpenCode ships a command that reports every skill it can see, and where it resolved each one from:

```bash
opencode debug skill                 # full JSON, includes a "location" per skill
opencode debug paths                 # confirms the config dir it is actually using
```

Codex has no equivalent command — list the directory instead. Its own built-in skills sit beside yours in `~/.codex/skills/.system/`, which this repo never touches.

```bash
ls ~/.codex/skills
```

GitHub Copilot has no equivalent command either — list the directory instead:

```bash
ls ~/.copilot/skills
```

## Agents

68 subagents from ECC, in [`agents/ecc/`](agents/ecc/) — the reviewers (`code-reviewer`, `security-reviewer`, and one per language), build-error resolvers, and planning agents. `afrus-pr` calls these by name.

**Unlike skills, agents are not one portable format.** Each tool wants its own, so `install.sh` does something different per tool instead of pretending otherwise:

| Tool | Directory | How |
|---|---|---|
| Claude Code | `~/.claude/agents/<name>.md` | Symlinked. The vendored format *is* Claude's. |
| OpenCode | `~/.config/opencode/agent/<name>.md` | **Converted** — different schema. |
| Codex | — | Not installed. Codex uses TOML with an unrelated schema. |
| GitHub Copilot | — | Not installed. No documented per-user agents directory. |

Skipping a tool is reported in the summary, not passed over quietly.

### Why OpenCode needs a conversion

Claude's frontmatter is invalid to OpenCode, and OpenCode does not warn and carry on — **one bad agent file makes it reject its entire configuration**, taking your skills down with it. So the files are generated by [`lib/to-opencode-agent.py`](lib/to-opencode-agent.py) rather than symlinked:

| Claude Code | OpenCode | Why |
|---|---|---|
| `tools: Read, Grep, Bash` | `tools: {read: true, …}` | A comma string is a hard schema error. |
| `color: red` | *dropped* | OpenCode wants `#rrggbb` or an enum; a bare colour name is a hard error. |
| `model: sonnet` | *dropped* | Not a valid `provider/model-id`. Dropping it inherits your configured default — which is what ECC's own OpenCode plugin does. |
| `name: code-reviewer` | *dropped* | The filename is the identifier. |
| — | `mode: subagent` | Required; has no Claude equivalent. |

Two consequences worth knowing:

- **These files are generated, so `git pull` does not refresh them.** Re-run `./install.sh` after pulling. Each one carries a `generated-by:` marker, which is also how the installer knows it may overwrite the file — a hand-written agent without the marker is left alone.
- **Agents the [ECC OpenCode plugin](https://github.com/affaan-m/ECC) already registers are left to it.** It ships 25 of them in native format, read from `~/.opencode/opencode.json`, so this repo converts the other 43. Two definitions of one agent only drift apart.

If a tool in the Claude agent's `tools:` list has no OpenCode equivalent — the MCP tools, addressed by a different naming scheme — the converter reports it rather than guessing, because the converted agent is then less capable than its Claude twin.

Agents installed at ECC 2.2.0 (`d8409a4`). Use `--no-agents` to install skills only.

## Collections

### `ecc` — 281 skills

Everything Claude Code, by [Affaan Mustafa](https://github.com/affaan-m/ECC). Language and framework patterns (TypeScript, Python, Go, Rust, Swift, Kotlin, C++, .NET), TDD workflows, verification loops, code review, agent harness construction. Vendored at repo version 2.1.0; file issues upstream.

### `ponytail` — 6 skills

The lazy senior dev, by [DietrichGebert](https://github.com/DietrichGebert/ponytail). Forces the simplest solution that actually works: question whether the task needs to exist (YAGNI), reach for the standard library before custom code, one line before fifty.

`ponytail`, `ponytail-review`, `ponytail-audit`, `ponytail-debt`, `ponytail-gain`, `ponytail-help`.

### `addyosmani` — 24 skills

The software-delivery lifecycle, by [Addy Osmani](https://github.com/addyosmani/agent-skills). Grouped into folders by function, following the seven stages its own README uses:

| Folder | Skills |
|---|---|
| `meta/` | `using-agent-skills` |
| `define/` | `interview-me`, `idea-refine`, `spec-driven-development` |
| `plan/` | `planning-and-task-breakdown` |
| `build/` | `incremental-implementation`, `test-driven-development`, `context-engineering`, `source-driven-development`, `doubt-driven-development`, `frontend-ui-engineering`, `api-and-interface-design` |
| `verify/` | `browser-testing-with-devtools`, `debugging-and-error-recovery` |
| `review/` | `code-review-and-quality`, `code-simplification`, `security-and-hardening`, `performance-optimization` |
| `ship/` | `git-workflow-and-versioning`, `ci-cd-and-automation`, `deprecation-and-migration`, `documentation-and-adrs`, `observability-and-instrumentation`, `shipping-and-launch` |

Eleven of these skills link to shared checklists as `../references/<file>.md`. That path only resolves if `references/` sits beside the skill, so the collection carries `skills/addyosmani/references/`, `install.sh` installs it alongside the skills, and each folder holds a `references -> ../references` symlink for the copies that stay in the repo.

### `vercel` — 1 skill

`find-skills`, by [Vercel Labs](https://github.com/vercel-labs/skills). Turns "is there a skill for X?" into a search: checks the [skills.sh](https://skills.sh/) leaderboard, falls back to `npx skills find <query>`, weighs install count and source reputation before recommending, and installs on request.

### `anthropic` — 19 skills

Anthropic's own official set, from [anthropics/skills](https://github.com/anthropics/skills): `xlsx`, `pptx`, `docx`, `pdf`, `webapp-testing`, `canvas-design`, `theme-factory`, `mcp-builder`, `skill-creator`, and others, several bundling real templates/assets rather than prose alone. The repo's `template/` (a blank scaffold for authoring new skills, not a skill itself) is excluded.

**No license.** Neither a LICENSE file, a license field, nor a license statement in the README exists upstream — see [`licenses/ANTHROPIC-SKILLS-LICENSE`](licenses/ANTHROPIC-SKILLS-LICENSE) for what that means in practice.

### `superpowers` — 13 skills

An entire dev process encoded as skills, by [Jesse Vincent](https://github.com/obra/superpowers): `writing-plans`, `systematic-debugging`, `verification-before-completion`, `subagent-driven-development`, `using-git-worktrees`, and more — spec → plan → TDD → review as a chain of skills that hand off to each other. Upstream ships 14; `test-driven-development` collides with addyosmani's skill of the same name (see [Name collisions](#name-collisions) below) and is excluded here in favor of it.

### `karpathy` — 1 skill

`karpathy-guidelines`, distilled from Andrej Karpathy's public notes on where AI coding goes wrong, from [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills): think first, keep it simple, make surgical changes, surface assumptions, define verifiable success criteria before starting.

### `mattpocock` — 29 skills

Matt Pocock's everyday coding setup, from [mattpocock/skills](https://github.com/mattpocock/skills), grouped the way the upstream repo groups them:

| Folder | Skills (sample) |
|---|---|
| `engineering/` (18) | `resolving-merge-conflicts`, plus TypeScript/testing/refactoring skills |
| `productivity/` (7) | `handoff`, `grill-me`, `grilling` |
| `misc/` (4) | `setup-pre-commit`, `scaffold-exercises` |

The upstream repo also has `deprecated/` (empty — no skills left in it) and `in-progress/` (8 skills the author himself has not marked ready). Both are excluded here; re-run the vendoring if you want the in-progress set anyway.

### `uiux-pro-max` — 6 skills

Design sense for agents, from [Next Level Builder](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill): `brand`, `design`, `ui-styling`, `banner-design`, `slides`, `ui-ux-pro-max` — logo/CIP/mockup generation, a token-driven design system, and a BM25-searched slide-deck builder with real scripts and CSV decision tables, not just prose. Upstream ships 7; `design-system` collides with ecc's skill of the same name (see [Name collisions](#name-collisions)) and is excluded here in favor of it. Vendored from `.claude/skills/` (canonical) rather than the near-duplicate copy under `cli/assets/skills/` (bundled for the project's own installer CLI).

### `caveman` — 20 skills

The compressed-context toolkit behind the "makes Claude talk like a caveman" pitch, from [Julius Brussee](https://github.com/JuliusBrussee/caveman): `caveman-commit`, `caveman-compress`, `cavecrew`, `surgical-patch`, `verify-and-stop`, and more, aimed at cutting token use through terser output and tighter verification loops. The upstream repo's compression *engine* is BSL-1.1 (not open source), but its `skills/` directory is explicitly carved out as MIT in the repo's own `LICENSING.md` — see [`licenses/CAVEMAN-LICENSE`](licenses/CAVEMAN-LICENSE). Vendored from the root `skills/` (20 skills); `plugins/caveman/skills/` is a smaller duplicate bundled for plugin-store packaging and was skipped.

### `taste` — 13 skills

Anti-slop design taste, from [Leonxlnx](https://github.com/Leonxlnx/taste-skill): `taste-skill` (v2, frontend), `taste-skill-v1`, `brutalist-skill`, `minimalist-skill`, `soft-skill`, `redesign-skill`, plus image-generation variants (`gpt-tasteskill`, `stitch-skill`, `imagegen-frontend-web/mobile`). Upstream's own installer treats the whole `skills/` folder as one set install-by-install-name, so all 13 are vendored together rather than picking one.

### `i-have-adhd` — 1 skill

`i-have-adhd`, by [Ayoub Ghriss](https://github.com/ayghri/i-have-adhd): reshapes agent output for a reader with ADHD — leads with the next action, numbers multi-step work, restates state across turns, gives concrete time estimates. Vendored from `skills/i-have-adhd/` (includes a bundled `agents/` subdirectory) rather than the slightly thinner `.cursor/skills/i-have-adhd/` copy.

### `awesome-claude-skills` — 15 skills

A curated subset of [ComposioHQ/awesome-claude-skills](https://github.com/ComposioHQ/awesome-claude-skills): `artifacts-builder`, `changelog-generator`, `file-organizer`, `video-downloader`, `invoice-organizer`, and others. The upstream repo actually contains 864 `SKILL.md` files, but 832 of them live under `composio-skills/` — auto-generated one-per-API stubs (`ably-automation`, `abuselpdb-automation`, …) tied to Composio's own integration platform, not general-purpose skills, and not vendored here. Of the remaining 28, excluded were: 8 that are unmodified copies of `anthropic` skills already vendored above, the `template-skill` placeholder, two Composio/Rube product-connector skills (`connect`, `connect-apps`), `skill-share` (references a `LICENSE.txt` that doesn't exist in its own folder), and `twitter-algorithm-optimizer` (AGPL-3.0 in its own frontmatter — a stricter, different license than the rest of the collection). See [`licenses/AWESOME-CLAUDE-SKILLS-LICENSE`](licenses/AWESOME-CLAUDE-SKILLS-LICENSE) for the full reasoning and the repo's own license statement (Apache-2.0 in the README; no separate LICENSE file upstream).

### Name collisions

Every tool here resolves skills by a flat folder name with no per-collection namespace, so two collections can't both own a name — whichever installs last silently shadows the other. Adding the nine collections above surfaced two:

| Name | Kept | Dropped | Why |
|---|---|---|---|
| `test-driven-development` | `addyosmani` | `superpowers` | addyosmani's is the more complete reference (test pyramid, sizing model, mocking hierarchy, browser-testing integration, a shared `../../references/testing-patterns.md`); superpowers' is a good but narrower behavioral-enforcement variant. |
| `design-system` | `ecc` | `uiux-pro-max` | ecc's is actively cross-referenced by another already-vendored skill (`product-lens`, via `/design-system audit`) that only ecc's audit mode supports; uiux-pro-max's version has no audit mode and is more tightly coupled to its own slide-generation system. |

If you want the dropped one instead, copy it out of the upstream repo under a different folder name — nothing about the collision is structural, it's just two collections that happened to pick the same skill name.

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

Re-runs the gates from scratch — work drifts, and stage 3's output is not evidence about stage 4. Runs the review agents (`code-reviewer`, `vue-reviewer`, `security-reviewer`, `pr-test-analyzer`, plus whatever the stack calls for — see [Agents](#agents)), fixes CRITICAL and HIGH, and reports MEDIUM/LOW in the PR rather than dropping them. Archives the OpenSpec change so `changes/` doesn't grow forever.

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

Drop it in `skills/<collection>/<name>/` and re-run `./install.sh`. A collection may also group its skills one level deeper by function — `skills/<collection>/<group>/<name>/`, as `addyosmani` does. Both layouts install flat, because that is the only shape the tools read.

## Licenses

This repo is MIT. The vendored collections keep their upstream licenses, preserved in [`licenses/`](licenses/):

- [`licenses/ECC-LICENSE`](licenses/ECC-LICENSE) — Copyright (c) 2026 Affaan Mustafa (covers `skills/ecc/` and `agents/ecc/`) — MIT
- [`licenses/PONYTAIL-LICENSE`](licenses/PONYTAIL-LICENSE) — Copyright (c) 2026 DietrichGebert — MIT
- [`licenses/VERCEL-SKILLS-LICENSE`](licenses/VERCEL-SKILLS-LICENSE) — Copyright (c) 2026 Vercel, Inc. — MIT
- [`licenses/ADDYOSMANI-LICENSE`](licenses/ADDYOSMANI-LICENSE) — Copyright (c) 2025 Addy Osmani — MIT
- [`licenses/SUPERPOWERS-LICENSE`](licenses/SUPERPOWERS-LICENSE) — Copyright (c) 2025 Jesse Vincent — MIT
- [`licenses/KARPATHY-LICENSE`](licenses/KARPATHY-LICENSE) — MIT per the repo's README; no separate LICENSE file upstream
- [`licenses/MATTPOCOCK-LICENSE`](licenses/MATTPOCOCK-LICENSE) — Copyright (c) 2026 Matt Pocock — MIT
- [`licenses/UIUX-PRO-MAX-LICENSE`](licenses/UIUX-PRO-MAX-LICENSE) — Copyright (c) 2024 Next Level Builder — MIT
- [`licenses/CAVEMAN-LICENSE`](licenses/CAVEMAN-LICENSE) — Copyright (c) 2026 Julius Brussee — MIT (scoped to `skills/`; the repo's compression engine is separately BSL-1.1 and not vendored here)
- [`licenses/TASTE-LICENSE`](licenses/TASTE-LICENSE) — Copyright (c) 2026 Leonxlnx — MIT
- [`licenses/I-HAVE-ADHD-LICENSE`](licenses/I-HAVE-ADHD-LICENSE) — Copyright (c) 2026 Ayoub Ghriss — MIT
- [`licenses/AWESOME-CLAUDE-SKILLS-LICENSE`](licenses/AWESOME-CLAUDE-SKILLS-LICENSE) — Apache-2.0 per the repo's README; no separate LICENSE file upstream
- [`licenses/ANTHROPIC-SKILLS-LICENSE`](licenses/ANTHROPIC-SKILLS-LICENSE) — **no license upstream** — read before relying on `skills/anthropic/`

All credit for the vendored collections goes to their authors. This repo bundles them for easier installation across four tools.
