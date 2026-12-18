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
| `supabase` | 1 | — | [supabase/agent-skills](https://github.com/supabase/agent-skills) | MIT |
| `shadcn` | 1 | — | [shadcn-ui/ui](https://github.com/shadcn-ui/ui) | MIT |
| `emilkowalski` | 5 | — | [emilkowalski/skills](https://github.com/emilkowalski/skills) | MIT |
| `wshobson` | 3 | — | [wshobson/agents](https://github.com/wshobson/agents) | MIT |
| `caveman` | 20 | — | [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) | MIT (`skills/` only) |
| `taste` | 13 | — | [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) | MIT |
| `i-have-adhd` | 1 | — | [ayghri/i-have-adhd](https://github.com/ayghri/i-have-adhd) | MIT |
| `awesome-claude-skills` | 15 | — | [ComposioHQ/awesome-claude-skills](https://github.com/ComposioHQ/awesome-claude-skills) | Apache-2.0 (README only) |
| `samuel` | 1 | — | [ar4mirez/samuel](https://github.com/ar4mirez/samuel) — just `flask` | MIT |
| `martin` | 4 | — | this repo | MIT |

## Install

Requires `bash`, `git`, and **Rust/Cargo** (installed via [rustup](https://rustup.rs)) to build the `martin-ctl` helper binary. `python3` is optional but needed to convert agents for OpenCode and run the `verify.sh` example driver — without it, everything else still installs.

Normal installs build `martin-ctl` in release mode (`tools/martin-ctl` → `skills/martin/martin-references/scripts/martin-ctl`); `--dry-run` skips the build. On Linux without a C linker (`cc`), the build uses the static musl target: `rustup target add x86_64-unknown-linux-musl`. Rebuild only the helper with `./lib/build-martin-ctl.sh`.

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
./install.sh --profile ts-web    # one skill per concern, for one stack
./install.sh --claude ecc        # only Claude Code, only ecc
./install.sh --opencode          # only OpenCode
./install.sh --codex vercel      # only Codex, only vercel
./install.sh --copilot vercel    # only GitHub Copilot, only vercel
./install.sh --no-agents         # skills only, leave subagents alone
./install.sh --copy              # copy instead of symlink
```

Skills that this repo did not install are **never overwritten** — they're reported as skipped. Delete them by hand if you want this repo to own them.

The standard profile for the Next.js + NestJS + PostgreSQL stack is `ts-web` (`./install.sh --profile ts-web`); use plain `./install.sh` only when you really want the whole catalogue.

### Profiles — install a subset, not the catalogue

A tool hands the model every installed skill's description at once to decide which to load. Two things make that choice worse: **size** — 444 descriptions, most for stacks a given project does not use — and **overlap**. The catalogue has three TDD skills, four debugging skills, two git workflows and two security checklists, and skills with overlapping descriptions compete for the same trigger: the one that fires is a coin toss rather than the best one.

A profile fixes both. It installs **one skill per concern**, and only for the stack you are working in:

```bash
./install.sh --profile ts-web     # Next.js + NestJS + PostgreSQL:  66 skills, 15 agents
./install.sh --profile py-web     # Django / Flask + PostgreSQL:    67 skills, 16 agents
./install.sh                      # the full catalogue again:      444 skills, 68 agents
```

**A profile install syncs.** It describes the whole installed set, not an addition to it, so switching from `ts-web` to `py-web` removes the Nest skills instead of leaving them behind. Only what this repo installed is ever removed — a skill or agent you put there yourself is never touched — and nothing is deleted from the repo: every skill stays one `./install.sh` away.

#### One skill per concern

[`profiles/CANON.md`](profiles/CANON.md) is where the picks are made and argued: for each concern, the canonical skill, the alternates it was chosen over, and why. `security-and-hardening` over `security-review` because it threat-models first and covers SSRF, supply chain and privacy, where the other spends a section on Solana. `test-driven-development` over `tdd-workflow` because it discovers the repo's real test commands before the first RED. And so on, 66 picks over 45 alternates. The 2026-12 curation pass behind the current profile is recorded in [`docs/SKILLS-RESEARCH.md`](docs/SKILLS-RESEARCH.md): `ts-web` carries ~5.7k description tokens against ~28.0k for the full catalogue (about 80% less skill-index context), while adding the highest-install official skills for visual direction, shadcn/ui, motion craft, PostgreSQL, auth and TypeScript types.

The alternates are not deleted — they stay in the repo, and any profile of your own can name them. What `lib/validate.sh` forbids is the *shipped* layers or `martin` naming one, so a routing table cannot quietly drift back to two skills per concern. Change your mind by moving a name between columns in `CANON.md`.

#### Layers

The two profiles share almost everything, so they are composed rather than copied:

| Layer | What | ts-web | py-web |
|---|---|:-:|:-:|
| [`core`](profiles/core.txt) | `martin` plus one canonical skill per stack-agnostic concern, production readiness audit, and the review agents every stack gets | ✓ | ✓ |
| [`web-react`](profiles/web-react.txt) | The frontend — frontend-design, ui-ux-pro-max, shadcn, Emil Kowalski motion/animation skills, React patterns, a11y, e2e/browser evidence | ✓ | ✓ |
| [`data`](profiles/data.txt) | Official Supabase PostgreSQL best practices, migrations, Redis | ✓ | ✓ |
| [`docs`](profiles/docs.txt) | Word, PDF, slides, spreadsheets — file-type triggers, so nearly free in trigger competition | ✓ | ✓ |
| [`ts-backend`](profiles/ts-backend.txt) | NestJS, Node route handlers and runtime, TypeScript types, auth implementation, Prisma; `typescript-reviewer` | ✓ | |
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

OpenCode skills are not slash commands in the way Claude Code's are. So every installed skill also gets an OpenCode command at `~/.config/opencode/commands/<skill>.md`, which makes it appear in the `/` picker and load that skill. [`commands/`](commands/) holds hand-written commands for the workflows that deserve better descriptions (`/martin-plan`, `/martin-work`, `/martin-verify`, `/martin-pr`); every other skill gets a generated command with the same effect. A command installs only when its skill is in the same run, and a profile prunes commands whose skill it drops.

> **`~/.opencode/` is not OpenCode's config directory.** It's where the ECC plugin installs itself, and it's a common thing to get wrong. OpenCode's global config lives under `~/.config/opencode/`.

### Verifying

Claude Code hot-loads skills — no restart needed.

OpenCode exposes both registries over its local API — skills include the path each one resolved from, commands include the slash commands from `~/.config/opencode/commands/`:

```bash
opencode api get /api/skill          # JSON, includes "path" per skill
opencode api get /api/command        # slash commands, including martin-*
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

68 subagents from ECC, in [`agents/ecc/`](agents/ecc/) — the reviewers (`code-reviewer`, `security-reviewer`, and one per language), build-error resolvers, and planning agents. `martin-verify` dispatches these by name, with a fallback skill for each where agents are unavailable.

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

### `supabase` — 1 skill

Official PostgreSQL guidance from [supabase/agent-skills](https://github.com/supabase/agent-skills): `supabase-postgres-best-practices` — 32 rule files covering query/index design, connection pooling, RLS and privileges, schema constraints/types, locking, data access patterns and monitoring. MIT; replaces the 3.8KB `ecc/postgres-patterns` summary as the canonical database skill while keeping it as an alternate.

### `shadcn` — 1 skill

Official shadcn/ui skill from [shadcn-ui/ui](https://github.com/shadcn-ui/ui): `shadcn`. Enforces shadcn composition rules for Radix/Base UI primitives, forms, fields, icons, chat, registry and design-system work. MIT; matches the React 19 + Tailwind + Radix stack the web profiles target and supersedes `uiux-pro-max/ui-styling`.

### `emilkowalski` — 5 skills

Design-engineering and motion craft from [emilkowalski/skills](https://github.com/emilkowalski/skills): `emil-design-eng`, `animate`, `review-animations`, `animation-performance`, `break-ui`. MIT. The upstream has 23 skills; these five are the high-signal set for building, reviewing, performance-tuning and edge-case-breaking UI without importing overlapping animation variants.

### `wshobson` — 3 skills

Selected backend robustness skills from [wshobson/agents](https://github.com/wshobson/agents): `auth-implementation-patterns` (JWT, refresh rotation, sessions, OAuth2, RBAC, ownership, password/rate-limit practices), `typescript-advanced-types` (generics, conditional/mapped types, type-safe API clients/emitters) and `nodejs-backend-patterns` (middleware, error handlers, pooling, caching, auth). MIT. Their `references/details.md` and `advanced-patterns.md` are vendored alongside.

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

## `martin` — the standard four-stage workflow for any project

```
/martin-plan ──▶ /martin-work ──▶ /martin-verify ──▶ /martin-pr
     │               │                 │                │
  approve         no push        gates + review     push + PR
  the plan                      + tests only if    (2 gates)
                                  needed
                              + durable docs
                                 in the PR
```

The standard workflow: four stages from request to merged PR, with durable decisions recorded during `martin-verify` so they enter the PR. There is no post-merge close stage. It runs in a single repo or several, with a `repos.json` registry (recommended; without one the helper falls back to `.claude/verify.sh` or `package.json` scripts), with or without OpenSpec, starting from a GitHub issue **or** from a sentence the user typed. Anything it cannot find, it detects and reports rather than refusing to start.

### Risk tiers drive the amount of ceremony

`martin-plan` classifies every task and records it in the run state. Higher tiers add checks; they never remove the non-negotiable floor (clean tree, real gates, no push/PR without approval).

| Tier | Criteria | Plan / work | Verify + durable docs |
|---|---|---|---|
| `high-risk` | **Direct triggers:** auth, permissions, payments, PII, security, schema/migrations, public contracts, architecture, multi-repo | Full TDD and design analysis | Mandatory gates + runtime auth/data/rollback evidence + risk-domain reviewers (security mandatory when applicable; DB only when data touched) + manual checklist where needed; ADR/observability-rollback line in PR |
| `standard` | Normal feature/bug across a few files | TDD by vertical slice | Mandatory gates; runtime proof where HTTP/UI behavior changed; one independent `code-reviewer` with minimalism questions folded in + specialists only for actual risk domains; diff coverage if available; manual only for subjective UX; trigger-bearing docs committed |
| `lite` | Docs, copy, rename, trivial local fix; no high-risk trigger; small scope | Short plan; focused test/check | Mandatory gates; no optional coverage/E2E/reviewers/manual unless risk appears; durable docs only if a real trigger exists |

File count and line count (`>5 files`, `>30 lines`) are **reevaluation signals**, not automatic tiers: a rename across 8 files is low risk; an auth bug in 1 file is high-risk. A new high-risk trigger discovered later updates the tier and is reported.

Model guidance: use the stronger reasoning model for `martin-plan` and the review step of `martin-verify`; a balanced coding model for `martin-work` (escalate after two repeated failures on the same test); a cheap/fast model for `martin-pr`. Keep the two push/PR approval gates separate — automation should never collapse an outward-facing yes.

### Minimalism gate, not a textbook

[`skills/martin/martin-references/design-principles.md`](skills/martin/martin-references/design-principles.md) is now a short diagnostic gate, not a SOLID/GRASP essay. Use it only when a structural choice is live; repo conventions (`CLAUDE.md`, `AGENTS.md`, ADRs, existing patterns) win.

Every proposed interface, abstraction, layer, config switch or dependency answers three questions in writing:

1. What existing code does this replace, or what duplication does it remove? (`file:line` + count)
2. What concrete failure breaks if I don't?
3. What does the reader pay?

No answer to (1) means write the line instead. Rejected ideas are recorded only with a verifiable trigger: default to a one-line `// Deferred: <what> until <trigger>` at the code site; ADRs only for high-risk architecture/data/contract decisions. Code comments are code edits made before final gates, never docs-only commits.

### Deterministic routing and compact state

[`skills/martin/martin-references/skill-routing.md`](skills/martin/martin-references/skill-routing.md) is a compact signal index. File-based routing is deterministic: `martin-ctl route` maps changed/planned paths and diff signals to skills and reviewer triggers; the model uses judgment only where paths do not tell the story. Security triggers stay non-negotiable.

Each run uses one ignored handoff file — `.claude/runs/<target-branch-slug>.md` — capped at ~60–80 lines, with `tier`, `target_branch`, one `repo: <name> base=<base> initial=<sha>` line per repo (base is per repo), acceptance criteria, relevant reuse inventory, trigger-bearing deferrals, TDD slices and machine-readable certification lines. Full logs/diffs stay under `/tmp/martin-verify/<branch-slug>/`. Each stage starts in a fresh session reading that state + the diff, so prior exploration, logs and chat are not re-read at every step.

The Rust helper [`tools/martin-ctl`](tools/martin-ctl/README.md) (built at install time to `skills/martin/martin-references/scripts/martin-ctl`) removes mechanical work from the model:

```bash
.../martin-references/scripts/martin-ctl context --root <workspace>
.../martin-references/scripts/martin-ctl state --branch <target-branch>   # ignored state path
.../martin-references/scripts/martin-ctl route --files <paths...>          # plan/work
.../martin-references/scripts/martin-ctl route --diff                      # verify actual diff
.../martin-references/scripts/martin-ctl pre-work --state <state>          # clean check + create branch from base
.../martin-references/scripts/martin-ctl verify --state <state>            # gates + logs + certification
.../martin-references/scripts/martin-ctl certify --state <state>           # docs-only commit after verify
.../martin-references/scripts/martin-ctl pre-pr --state <state>            # cert + tier + base mergeability
```

Gate statuses are explicit: `PASS`/`FAIL`, `NOT_APPLICABLE`, `SKIP` (tool absent), `NOT_RUN` (mandatory but not executed) and `NOT_VERIFIED`. `VERIFIED_AT` certifies local evidence only; remote CI status (`PENDING`/`PASS`/`FAIL`) is tracked separately. `martin-verify` is the single owner of gates, diff coverage, review and docs: `standard` runs one independent `code-reviewer` with minimalism questions folded into the same pass; `high-risk` adds a separate `ponytail-review` plus specialists only for risk domains actually touched; `lite` runs none unless risk appears. Reviewers receive only acceptance criteria + `diff -U5` + touched tests and return terse findings. If verification edits code, the fix is committed, the helper re-runs gates/runtime and updates certification; repeated failure escalates. `martin-pr` uses `pre-pr` to validate clean tree, `CODE_VERIFIED_AT`/`VERIFIED_AT`, docs-only gaps, tier coherence and real base mergeability (`git merge-tree`, with warnings for shared/lock/contract paths), then pushes and opens the PR behind its two approval gates — without re-running checks or reviewers.

### Documentation lives in verify, not in a fifth stage

There is no `martin-close`. Anything durable must exist in the same PR so it survives review and merge:

- `Deferred:` items with a verifiable trigger → one-line `// Deferred: <what> until <trigger>` comment at the code site (code edit, made before final gates), or an ADR via `architecture-decision-records` for architecture/data/public-contract/security decisions (high-risk).
- No trigger → dropped; never create empty ADRs, changelogs or debt entries. "Nothing worth recording" is a normal outcome.
- `MEDIUM`/`LOW` findings → tracked or explicitly accepted in the PR body's *Findings* section. For `high-risk`, the PR must include an **Observability / rollback** line: what log/metric/endpoint to watch after merge and how to revert.
- `martin-ctl verify` writes `CODE_VERIFIED_AT` (commit whose code passed gates), `VERIFIED_AT` (final certified commit) and `VERIFY`; the model never hand-writes them. A later docs-only commit (`.md`/`docs/` only) is certified with `martin-ctl certify`; any code/config/generated/test edit requires `verify` again. `martin-pr` checks both.
- Verify proves local/test behavior only. It never claims production confirmation; deployment/rollback execution and post-deploy observation (canary/CI) stay outside the model workflow. When a PR merges, `Closes #<N>` handles the issue and the repo/CI should auto-delete the branch.

### Operational rules that are not negotiable

The hard-won, stack-independent rules: the base branch comes from `repos.json` (or the repo-configured default; ask if ambiguous) — never `origin/HEAD`, `gh` defaults or a folder name; a `lint` script with `--fix` baked in or tests with `-u` mutate the tree a gate is judging; a bare `vitest` is watch mode and hangs in a non-tty; "nothing ran" is never reported as "everything passed"; a bug fix starts with a test that fails *for the reported reason*; and nothing outward-facing happens without an explicit yes.

**Deterministic parallelism:** independent deterministic work (multi-repo checks, file lists, read-only scans) uses all cores via `xargs`: `find <paths> -print0 | xargs -0 -n1 -P "$(getconf _NPROCESSORS_ONLN || echo 4)" <command>` with per-item logs. Never parallelize ordered per-repo gates (`build → test → lint`), commands sharing a DB/service/port/fixture, or writers to the same files.

### Registry and verify driver

The bundled [`examples/`](examples/) make repo knowledge **data** instead of prose. The `martin-*` skills read it: base branches, install commands, verify gates, coverage and i18n paths are not reconstructed from memory each session. That matters most solo, where nobody else notices lint quietly never ran, and it gets *stronger* in a multi-repo workspace.

- Single repo — [`examples/single-repo-registry/`](examples/single-repo-registry/): one entry, same schema, same driver
- Multiple repos — [`examples/multi-repo-registry/`](examples/multi-repo-registry/): one entry per repo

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

Each repo records its slug, base branch, install command, verify gates, coverage command, i18n path and notes. The `verify.sh` example driver prints PASS/FAIL/SKIP + failure tails, keeps logs under `/tmp/martin-verify/`, and fails if a gate mutates the tree. `martin-verify` uses `martin-ctl verify --state` as the certification runner (same registry commands, per-gate logs under `/tmp/martin-verify/<target-branch-slug>/<repo>/`, automatic `CODE_VERIFIED_AT`/`VERIFIED_AT` lines); `martin-pr` never re-runs it.

The traps encoded in the template are real ones, and they're the reason the registry exists at all:

| Trap | Why it bites |
|---|---|
| `lint` with `--fix` baked in | **Mutates the tree.** A gate must not rewrite the code it's judging. |
| Bare `vitest` / `jest --watch` | **Watch mode.** Hangs forever in a non-tty. Gates need `vitest run`. |
| `origin/HEAD` | A stale local cache, regularly wrong. The authoritative base is the registry (or repo-configured default); if ambiguous, ask. Recent merged PRs are only corroboration. |
| A repo with no linter | Must record a visible SKIP. "Nothing ran" is not "everything passed". |
| A repo with no gates at all | `verify.sh` exits **non-zero** rather than printing a false pass. |
| Directory name ≠ repo name | `gh` needs the slug, not the folder. |
| Test snapshots / codegen mutate files | `-u` and build scripts can rewrite tracked files; `verify.sh` checks `git status` after gates and fails on mutation. |

### Adapting it to your own project

The skills are written against the registry, not against any specific company's repos — the names in the template are placeholders. To adopt them:

1. Copy `repos.json` and optionally `verify.sh` into your workspace's `.claude/`
2. Fill in your repos; set each base branch explicitly from the repo configuration (or ask when ambiguous), using one `base` per repo; recent merged PRs are only corroboration
3. Point `$TEST_USER` / `$TEST_PASS` at a test account in your `.env`
4. Let `martin-plan` write `.claude/runs/<target-branch-slug>.md` (tier, `target_branch`, `repo: <name> base=<base> initial=<sha>` lines) and keep it under ~60–80 lines
5. Follow the project's own plan/OpenSpec convention; if it has none, `martin-plan` writes the plan in the conversation. Durable decisions live in `martin-verify` and enter the PR; there is no post-merge close skill
6. Use `martin-ctl pre-work → verify → certify (docs-only) → pre-pr`; `pre-pr` validates real base mergeability with `git merge-tree`, tier coherence and `CODE_VERIFIED_AT`/`VERIFIED_AT`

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
- [`licenses/SUPABASE-LICENSE`](licenses/SUPABASE-LICENSE) — Copyright (c) Supabase — MIT
- [`licenses/SHADCN-LICENSE`](licenses/SHADCN-LICENSE) — Copyright (c) shadcn — MIT
- [`licenses/EMILKOWALSKI-LICENSE`](licenses/EMILKOWALSKI-LICENSE) — Copyright (c) Emil Kowalski — MIT
- [`licenses/WSHOBSON-LICENSE`](licenses/WSHOBSON-LICENSE) — Copyright (c) wshobson — MIT

All credit for the vendored collections goes to their authors. This repo bundles them for easier installation across four tools.
