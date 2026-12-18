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

Helper: `../martin-references/scripts/martin-ctl.py`.

## 1. Confirm state, base and branch

```bash
python3 <skill-dir>/../martin-references/scripts/martin-ctl.py context
```

- Match the state file's repo/base/head. If the tree is dirty, **stop and ask** — never stash or discard work.
- Base comes from the state/registry (or repo-configured default); never substitute `origin/HEAD` or `gh`'s default.
- Branch naming: `fix/<ref>-<slug>` or `feat/<ref>-<slug>` — no `#`, short kebab-case; same branch name across repos. No tracker? Short descriptive slug.
- If the branch does not exist: fetch origin, update base, create it. Do not force-push or rewrite history.

## 2. Load stack skills once

Run `martin-ctl.py route --files <planned files...>` (or `--root <workspace>`) and load the listed skills with `../martin-references/skill-routing.md` before editing. State which skills you loaded; if a routed skill does not help, say so in one line and skip it. Re-check security triggers before touching auth, secrets, uploads, outbound URLs, payments or personal data (`security-and-hardening`, `auth-implementation-patterns` when applicable).

## 3. Implement by slice, test-first

- **`fix/`:** write a test that reproduces the reported bug and **fails for the reported reason**; show the failing output; fix the root cause (route to `systematic-debugging` if unclear); run the affected suite for regressions.
- **`feat/`:** batch by **vertical slice**, not micro-line — write the behavior tests for the slice, run red once, implement the minimum, run green, refactor only real duplication, commit. Do not start the next slice while red.
- **`lite` tier:** a focused test or targeted check appropriate to the change; skip heavy ceremony unless the change reveals a real risk (then report/escalate).

Commit at each green point with the repo's convention (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`, `chore:`, `perf:`, `ci:`). Conventional commits unless the repo differs.

## 4. Keep it minimal without repeating the ritual

Apply the design gate only when you are tempted to add structure mid-flight — a helper "while we are here", an interface for a possible second provider, a never-varied config. What exists today that this removes? No answer → write the duplicated line and note the deferral with its trigger.

Do **not** reload `ponytail` at every green point. A one-line self-check after a slice is enough: can anything I added be deleted without failing a test? The full `ponytail-review` pass happens once in `martin-verify`.

If the diagnosis from stage 1 named a real existing problem (duplication at three sites, swallowed error, leaked concrete driver), fix it in the task it belongs to and name the evidence.

## 5. Keep the user in control

- Explain what you are about to touch and why; report surprises (dead code, unrelated bug, wrong plan assumption) instead of silently expanding scope.
- Approved plan authorizes the sensitive changes it explicitly lists. Any **new** sensitive change outside that scope needs explicit confirmation: database schema/migrations, API contracts, authentication/authorization, payment logic, production config, dependency changes, deletions, broad refactors.
- If two designs are defensible, present `OPTIONS: A/B/C` with a recommendation; do not silently pick.
- If the plan is wrong, stop and say so.

## 6. Clean handoff — do not push

Before handing off: remove temporary/debug artifacts, ensure no stray logs or `.only`, run the affected checks once, and leave a clean committed tree. Update the state file's `repos:` line with the final commit(s) (do not write `VERIFIED_AT` yet — that belongs to `martin-verify`).

Report per repo: branch, commits, files changed, skills loaded, deferrals with triggers, unresolved notes. **No push.** Hand off to a fresh session: `/martin-verify <state-file>`; pushing is gated in `martin-pr` only after verification.
