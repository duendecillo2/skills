---
name: martin-work
description: >
  Stage 2 of the martin workflow. Implements an approved plan test-first from
  a compact run-state file: branches from the confirmed base, batches feature
  work into vertical slices, keeps changes minimal, commits at green points and
  never pushes. Use after a plan is approved, or when the user says "implementa",
  "empeza a trabajar", "implement this", or invokes /martin-work.
---

# martin-work

Stage 2 of 4. Implement an **already approved** plan. Start from a fresh session and read `.claude/runs/<branch>.md` (the state file) + only the files it names. If no approved plan/state exists, stop and run `martin-plan`.

Helper: `../martin-references/scripts/martin-ctl` (Rust binary built by `install.sh`).

## 1. Establish branches deterministically

```bash
<skill-dir>/../martin-references/scripts/martin-ctl pre-work --state <state-file>
```

`pre-work` reads `target_branch` and each repo's `base`/`initial` from the state, refuses a dirty tree, fetches the base, and creates/checks out `target_branch` from the fresh base in every repo. Never stash, discard, force-push or rewrite history. If it blocks, report the exact reason and stop.

- Base comes from the state/registry (or repo-configured default); never substitute `origin/HEAD` or `gh`'s default.
- Branch naming was fixed in plan: `fix/<ref>-<slug>` or `feat/<ref>-<slug>` — no `#`, short kebab-case; same branch name across repos. No tracker? Short descriptive slug.
- If the user renames the branch, update `target_branch` in the state (and its filename) before continuing.

## 2. Load stack skills once

Run `martin-ctl route --files <planned files...>` (or `--root <workspace>`) and load the listed skills with `../martin-references/skill-routing.md` before editing. State which skills you loaded; if a routed skill does not help, say so in one line and skip it. Re-check security triggers before touching auth, secrets, uploads, outbound URLs, payments or personal data (`security-and-hardening`, `auth-implementation-patterns` when applicable).

## 3. Implement by slice, test-first

- **`fix/`:** write a test that reproduces the reported bug and **fails for the reported reason**; show the failing output; fix the root cause (route to `systematic-debugging` if unclear); run the affected suite for regressions.
- **`feat/`:** batch by **vertical slice**, not micro-line — write the behavior tests for the slice, run red once, implement the minimum, run green, refactor only real duplication, commit. Do not start the next slice while red.
- **`lite` tier:** a focused test or targeted check appropriate to the change; skip heavy ceremony unless the change reveals a real risk (then report and update the tier).

Commit **once per coherent slice**, with tests and code together and refactor inside the same slice when it belongs there — not one commit per micro green point. Use the repo's convention (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`, `perf:`, `ci:`). Conventional commits unless the repo differs. Stage explicit paths only — **never `git add -A` or `git add .`** (avoid `.claude/runs/`, screenshots, `test-results/`).

## 4. Keep it minimal without repeating the ritual

Apply the design gate only when you are tempted to add structure mid-flight — a helper "while we are here", an interface for a possible second provider, a never-varied config. What existing code does this replace or what duplication does it remove? No answer → write the line instead and note a deferral only with its trigger.

Do **not** reload `ponytail` at every green point. A one-line self-check after a slice is enough: can anything I added be deleted without failing a test? The full `ponytail-review` pass happens once in `martin-verify`.

If the diagnosis from stage 1 named a real existing problem (duplication at three sites, swallowed error, leaked concrete driver), fix it in the task it belongs to and name the evidence.

## 5. Keep the user in control

- Explain what you are about to touch and why; report surprises (dead code, unrelated bug, wrong plan assumption) instead of silently expanding scope.
- Approved plan authorizes the sensitive changes it explicitly lists. Any **new** sensitive change outside that scope needs explicit confirmation: database schema/migrations, API contracts, authentication/authorization, payment logic, production config, dependency changes, deletions, broad refactors.
- If two designs are defensible, present `OPTIONS: A/B/C` with a recommendation; do not silently pick.
- If the plan is wrong, stop and say so.

## 6. Clean handoff — do not push

Before handing off: remove temporary/debug artifacts, ensure no stray logs or `.only`, run the affected checks once, and leave a clean committed tree. Do not write `VERIFIED_AT` / `CODE_VERIFIED_AT` — `martin-verify`'s helper owns certification. Keep the state compact (~60–80 lines); raw logs go under `/tmp/martin-verify/<branch-slug>/`.

Report per repo: branch, commits, files changed, skills loaded, deferrals with triggers, unresolved notes. **No push.** Hand off to a fresh session: `/martin-verify <state-file>`; pushing is gated in `martin-pr` only after verification.
