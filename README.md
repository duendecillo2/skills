# skills

Agent skills for **Claude Code** and **OpenCode**, in one place.

Both tools read the same format — `<skills-dir>/<skill-name>/SKILL.md` — so one repo installs to either or both.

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

By default this symlinks every collection into whichever tools it finds (`~/.claude/skills`, `~/.opencode/skills`), so a later `git pull` updates everything at once.

```bash
./install.sh --list              # collections and counts
./install.sh --dry-run           # show what would happen, write nothing
./install.sh afrus ponytail      # only these collections
./install.sh --claude ecc        # only Claude Code, only ecc
./install.sh --copy              # copy instead of symlink
```

Existing skills that this repo did not install are **never overwritten** — they're reported as skipped. Delete them by hand if you want this repo to own them.

## Collections

### `ecc` — 281 skills

Everything Claude Code, by [Affaan Mustafa](https://github.com/affaan-m/ECC). Language and framework patterns (TypeScript, Python, Go, Rust, Swift, Kotlin, C++, .NET), TDD workflows, verification loops, code review, agent harness construction, and more. Vendored here at repo version 2.1.0; upstream is the place to file issues.

### `ponytail` — 6 skills

The lazy senior dev, by [DietrichGebert](https://github.com/DietrichGebert/ponytail). Forces the simplest solution that actually works: question whether the task needs to exist (YAGNI), reach for the standard library before custom code, one line before fifty. `ponytail`, `ponytail-review`, `ponytail-audit`, `ponytail-debt`, `ponytail-gain`, `ponytail-help`.

### `afrus` — 4 skills

A four-stage issue workflow for **multi-repo workspaces**, where one issue routinely spans a backend and a frontend in different repos with different conventions.

```
afrus-plan  ->  afrus-work  ->  afrus-verify  ->  afrus-pr
```

- **`afrus-plan`** — read the GitHub issue exhaustively, trace the real execution path, optionally query production read-only, produce an OpenSpec change with a TDD-ordered task list. **Stops for approval.**
- **`afrus-work`** — sync the correct base branch from the registry, create issue branches, implement test-first. Bug flow differs from feature flow: a defect starts with a test that fails *for the reported reason*. **Does not push.**
- **`afrus-verify`** — run the build/test/lint gates, scoped i18n completeness, local API calls with curl, local UI with Playwright, then hand the user a manual checklist.
- **`afrus-pr`** — re-verify from scratch, run review agents, archive the OpenSpec change, then **ask before pushing** and **ask again before opening the PR**.

Three hard approval gates by design: after the plan, before `git push`, before the PR.

#### The registry

These skills are driven by a `.claude/repos.json` registry rather than by prose. That's the whole idea: **prose checklists get partially executed, data doesn't.** The registry holds, per repo, the GitHub slug, the base branch, the verify commands, and the traps.

A template and a working gate driver are in [`examples/multi-repo-registry/`](examples/multi-repo-registry/):

```bash
cp examples/multi-repo-registry/repos.example.json  <your-workspace>/.claude/repos.json
cp examples/multi-repo-registry/verify.sh           <your-workspace>/.claude/verify.sh
# edit repos.json for your repos, then:
./.claude/verify.sh --list
./.claude/verify.sh                  # auto-selects repos off base or dirty
./.claude/verify.sh api-service      # explicit
```

The traps encoded in that template are real ones worth stealing:

- A `lint` script with `--fix` baked in **mutates the tree**. A gate must not rewrite the code it's judging — call the linter bare.
- A bare `vitest` / `jest --watch` test script is **watch mode** and hangs forever in a non-tty. Gates need `vitest run`.
- `origin/HEAD` is a stale local cache and is regularly wrong. The authoritative base is what recent merged PRs targeted: `gh pr list --state merged --json baseRefName`.
- A repo with **no linter** should record a visible SKIP, never a silent pass. `verify.sh` exits non-zero when a repo has no automated gate at all, because "nothing ran" is not "everything passed".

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

This repo is MIT. The vendored collections keep their own upstream MIT licenses, preserved in [`licenses/`](licenses/):

- [`licenses/ECC-LICENSE`](licenses/ECC-LICENSE) — Copyright (c) 2026 Affaan Mustafa
- [`licenses/PONYTAIL-LICENSE`](licenses/PONYTAIL-LICENSE) — Copyright (c) 2026 DietrichGebert

All credit for `ecc` and `ponytail` goes to their authors. This repo just bundles them for easier installation across two tools.
