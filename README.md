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
| `samuel` | 1 | — | [ar4mirez/samuel](https://github.com/ar4mirez/samuel) — just `flask` | MIT |
| `martin` | 5 | — | this repo | MIT |
| `afrus` | 4 | — | this repo — **opt-in**, see below | MIT |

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
./install.sh martin ponytail     # only these collections
./install.sh afrus               # opt-in collections install only when named
./install.sh --profile ts-web    # one skill per concern, for one stack
./install.sh --claude ecc        # only Claude Code, only ecc
./install.sh --opencode          # only OpenCode
./install.sh --codex vercel      # only Codex, only vercel
./install.sh --copilot vercel    # only GitHub Copilot, only vercel
./install.sh --no-agents         # skills only, leave subagents alone
./install.sh --copy              # copy instead of symlink
```

Skills that this repo did not install are **never overwritten** — they're reported as skipped. Delete them by hand if you want this repo to own them.

**Opt-in collections.** A collection listed in `OPT_IN_ONLY` at the top of `install.sh` is versioned here but stays out of the default install, and only lands when you name it. Right now that's just `afrus`: it answers the same sentences `martin` does ("implementa el issue 1500"), and two skills competing for one trigger makes the pick a coin toss.

### Profiles — install a subset, not the catalogue

A tool hands the model every installed skill's description at once to decide which to load. Two things make that choice worse: **size** — 436 descriptions, most for stacks a given project does not use — and **overlap**. The catalogue has three TDD skills, four debugging skills, two git workflows and two security checklists, and skills with overlapping descriptions compete for the same trigger: the one that fires is a coin toss rather than the best one.

A profile fixes both. It installs **one skill per concern**, and only for the stack you are working in:

```bash
./install.sh --profile ts-web     # Next.js + NestJS + PostgreSQL:  58 skills, 15 agents
./install.sh --profile py-web     # Django / Flask + PostgreSQL:    62 skills, 16 agents
./install.sh                      # the full catalogue again:      436 skills, 68 agents
```

**A profile install syncs.** It describes the whole installed set, not an addition to it, so switching from `ts-web` to `py-web` removes the Nest skills instead of leaving them behind. Only what this repo installed is ever removed — a skill or agent you put there yourself is never touched — and nothing is deleted from the repo: every skill stays one `./install.sh` away.

#### One skill per concern

[`profiles/CANON.md`](profiles/CANON.md) is where the picks are made and argued: for each concern, the canonical skill, the alternates it was chosen over, and why. `security-and-hardening` over `security-review` because it threat-models first and covers SSRF, supply chain and privacy, where the other spends a section on Solana. `test-driven-development` over `tdd-workflow` because it discovers the repo's real test commands before the first RED. And so on, 55 picks over 33 alternates.

The alternates are not deleted — they stay in the repo, and any profile of your own can name them. What `lib/validate.sh` forbids is the *shipped* layers or `martin` naming one, so a routing table cannot quietly drift back to two skills per concern. Change your mind by moving a name between columns in `CANON.md`.

#### Layers

The two profiles share almost everything, so they are composed rather than copied:

| Layer | What | ts-web | py-web |
|---|---|:-:|:-:|
| [`core`](profiles/core.txt) | `martin` plus one canonical skill per stack-agnostic concern, and the review agents every stack gets | ✓ | ✓ |
| [`web-react`](profiles/web-react.txt) | The frontend — React always | ✓ | ✓ |
| [`data`](profiles/data.txt) | PostgreSQL, migrations, Redis | ✓ | ✓ |
| [`docs`](profiles/docs.txt) | Word, PDF, slides, spreadsheets — file-type triggers, so nearly free in trigger competition | ✓ | ✓ |
| [`ts-backend`](profiles/ts-backend.txt) | NestJS, Prisma, Node route handlers; `typescript-reviewer` | ✓ | |
| [`py-backend`](profiles/py-backend.txt) | Django, Flask, Celery, pytest; `python-reviewer`, `django-reviewer` | | ✓ |

A profile line is a **collection** (the whole thing), a **skill** (just that one — names are unique across collections, and the validator fails if that stops being true, which is what lets a profile trim inside `ecc`'s 281), **`@layer`** to include another file, or **`agent:name`**. A profile installs exactly the agents it lists — with one exception it cannot reach: in OpenCode, the 25 agents the ECC plugin registers stay regardless, because they come from the plugin in `~/.opencode/`, not from this repo. Shared `*references/` directories come along automatically.

Copy a profile and edit it to make your own.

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

68 subagents from ECC, in [`agents/ecc/`](agents/ecc/) — the reviewers (`code-reviewer`, `security-reviewer`, and one per language), build-error resolvers, and planning agents. `martin-pr` dispatches these by name, with a fallback skill for each where agents are unavailable.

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

## Validation

Working solo there is no reviewer on the other side of a PR, so the gate that catches mistakes has to be a machine. [`lib/validate.sh`](lib/validate.sh) is that gate, and the **same script** runs in three places — locally, in the pre-commit hook, and in CI — so a green commit means a green pipeline.

```bash
./lib/validate.sh          # full output
./lib/validate.sh --quiet  # only failures
```

| Check | The failure it prevents |
|---|---|
| Frontmatter on every `SKILL.md` and agent | A skill a tool silently refuses to load, still costing index space |
| No duplicate skill names across collections | Two collections claiming one name in the flat namespace; whichever installs last wins and the other is unreachable |
| Routing table names things that exist | A `martin` routing row pointing at a skill or agent that was never vendored — fails quietly, which is worse than having no table |
| Profiles resolve | A typo installing fewer skills than intended: everything still works, just less |
| `../*references/` links resolve | A shared reference that stops resolving once installed flat |
| README relative links resolve | Docs rotting against a moved file |
| `install.sh` / converter syntax | A broken installer |

Two of these are not hypothetical — they are bugs this repo actually shipped: a routing table referencing a `test-coverage` agent that does not exist upstream (the real name is `pr-test-analyzer`), and two collections both claiming `design-system`.

**Enable the hook, once per clone:**

```bash
git config core.hooksPath hooks
```

[`hooks/pre-commit`](hooks/pre-commit) then runs the validator before every commit; `git commit --no-verify` bypasses it deliberately. CI ([`.github/workflows/validate.yml`](.github/workflows/validate.yml)) runs the same script plus an installer dry run and converts all 68 agents, because one invalid agent file makes OpenCode reject its entire configuration.

### Git guardrails

[`.claude/hooks/block-dangerous-git.sh`](.claude/hooks/block-dangerous-git.sh) is a `PreToolUse` hook that refuses destructive git commands from the agent before they run: `reset --hard`, `clean -f`, `branch -D`, `checkout .`, `restore .`, and `push --force`.

A plain `git push` is deliberately **not** blocked — it is additive rather than destructive, and `martin-pr` already gates it behind an explicit approval, so blocking it here would just refuse a yes you already gave. Add it to the list in that script if you would rather the agent never push at all.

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

## `martin` — a five-stage workflow for any project

```
/martin-plan ──▶ /martin-work ──▶ /martin-verify ──▶ /martin-pr ──▶ /martin-close
     │               │                 │                │               │
  approve         no push         user tests        push + PR      write down
  the plan                       it manually        (2 gates)     what was decided
```

The four stages `afrus` has, plus a fifth that closes the loop — with every dependency made optional and the design vocabulary made explicit. It runs in a single repo or several, with or without a `repos.json` registry, with or without OpenSpec, starting from a GitHub issue **or** from a sentence the user typed. Anything it cannot find, it detects and reports rather than refusing to start.

### Design principles as a diagnostic lens, not a target shape

The thing that makes this collection worth having is what it *refuses* to do. SOLID, GRASP and Clean Code live in [`skills/martin/martin-references/design-principles.md`](skills/martin/martin-references/design-principles.md) as **vocabulary for naming a problem that already exists**, never as a shape to build toward.

Every abstraction has to clear a three-question gate, answered in writing:

1. What exists **today** that this removes? (with `file:line` and a count)
2. What breaks if I don't? (a concrete failure, not a feeling)
3. What does the reader pay? (one more indirection to follow)

No answer to (1) means it does not get built — the idea gets recorded with the trigger that would change the answer ("extract a strategy once a third payment provider lands"). A deferred pattern with a named trigger is a decision; without one it is a wish.

Each SOLID principle is written as **smell → evidence to cite → minimal fix → what not to do**, and there is an explicit *reject on sight* list: speculative interfaces, indirection with one caller, config for values that never vary, wrappers that only forward, a generic with one instantiation. The sharpest entry is the DIP caveat — an interface with one implementation, no second one planned, and no test that needs a seam is not dependency inversion, it is ceremony.

### A routing table, because prose checklists get half-executed

[`skills/martin/martin-references/skill-routing.md`](skills/martin/martin-references/skill-routing.md) maps a signal to the catalog skill that handles it — `.tsx` → `react-patterns`, a Nest controller → `nestjs-patterns`, any migration → `database-migrations`, a red build → the `build-error-resolver` agent. Same reasoning as the registry that `afrus` uses for build commands: knowledge encoded as data either gets used or fails loudly, while a checklist written in prose gets partially executed and quietly skipped.

Every skill and agent named in that table was verified present in this repo. The security row is not a judgment call: auth, user input reaching a query or a path, secrets, uploads, user-controlled outbound URLs, payments or personal data means `security-review` and `security-and-hardening` get read at plan time, not at review time.

`martin-pr` dispatches the ECC review agents that match the diff — and because agents only install for Claude Code and OpenCode, the table carries a fallback skill per agent so the review stage still does something real under Codex and Copilot.

### Stage 5 exists because nothing else writes anything down

Stages 1–4 end at a merged PR, and every reason the change took the shape it did evaporates with the conversation. On a team that survives in other people's heads. Working solo it survives nowhere, and in six months a deliberately deferred abstraction reads as an oversight.

[`martin-close`](skills/martin/martin-close/SKILL.md) rescues the three things that are expensive to reconstruct: the deferred design decisions **with their triggers** (to an ADR, a comment, or project memory), whether the change actually worked where it shipped rather than just locally, and the one thing worth doing differently — where "nothing worth recording" is an explicitly legitimate answer, because forcing a lesson out of every change produces clutter that buries the real ones.

### What it kept from `afrus`

The operational scar tissue, which is stack-independent: `origin/HEAD` is a stale cache so the base branch comes from recently merged PRs; a `lint` script with `--fix` baked in mutates the tree it is judging; a bare `vitest` is watch mode and hangs in a non-tty; "nothing ran" is never reported as "everything passed"; a bug fix starts with a test that fails *for the reported reason*; and nothing outward-facing happens without an explicit yes.

---

## `afrus` — the original, wired to one workspace

**Opt-in:** `./install.sh afrus`. This is the collection `martin` was generalised from, kept unchanged because it encodes assumptions that are correct for one specific setup and wrong as defaults.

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

The driver handles both layouts; choose the template that matches your workspace:

- Single repo — [`examples/single-repo-registry/`](examples/single-repo-registry/): one entry, same value of the registry concept (the gate commands become data)
- Multiple repos — [`examples/multi-repo-registry/`](examples/multi-repo-registry/): one entry per repo, the reason the registry exists

**Single repo:**

```bash
mkdir -p <project>/.claude
cp examples/single-repo-registry/repos.example.json  <project>/.claude/repos.json
cp examples/multi-repo-registry/verify.sh            <project>/.claude/verify.sh
# edit repos.json, then:
./.claude/verify.sh --list
./.claude/verify.sh
```

**Multiple repos:**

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
- [`licenses/SAMUEL-LICENSE`](licenses/SAMUEL-LICENSE) — Copyright (c) 2025 ar4mirez — MIT
- [`licenses/AWESOME-CLAUDE-SKILLS-LICENSE`](licenses/AWESOME-CLAUDE-SKILLS-LICENSE) — Apache-2.0 per the repo's README; no separate LICENSE file upstream
- [`licenses/ANTHROPIC-SKILLS-LICENSE`](licenses/ANTHROPIC-SKILLS-LICENSE) — **no license upstream** — read before relying on `skills/anthropic/`

All credit for the vendored collections goes to their authors. This repo bundles them for easier installation across four tools.
