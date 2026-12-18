---
name: martin-verify
description: >
  Stage 3 of the 4-stage martin workflow. Proves an approved change works with the
  minimum evidence its risk tier requires: runs the project's real gates with
  compact logs, exercises only affected runtime/UI behavior, checks diff
  coverage, runs one diff-level laziness review and conditional reviewers,
  records durable decisions/ADRs into the same change so they enter the PR, and
  certifies an exact commit. Never reports a gate as passing unless it ran.
  Use after implementing a change, or when the user says "verifica", "corre los
  tests", "verify this", or invokes /martin-verify.
---

# martin-verify

Stage 3 of 4. This is the **single owner** of build/test/lint, coverage, diff-level `ponytail-review`, conditional reviewers and durable decisions documentation. There is **no fifth close stage**: anything worth preserving is written and committed here so it enters the same PR. `martin-pr` only publishes the certified state and re-runs none of it. **Never report a gate as passing unless it actually ran in this session after the last edit.**

Helper: `../martin-references/scripts/martin-ctl.py`. Start from the run-state file (`.claude/runs/<branch>.md`); read only that file, the diff and files needed for failures — not the whole prior conversation.

## 0. Establish the exact state

```bash
python3 <skill-dir>/../martin-references/scripts/martin-ctl.py context
```

- Confirm the working tree is committed and clean (`git status --porcelain` empty); if not, stop and ask the user to commit. Record `branch` and `head` per repo.
- Use the tier from the state file (`lite` / `standard` / `high-risk`) to choose the depth below.

## 1. Gates — authoritative, compact, fail-fast

Authority: **CI defines the required merge gates → `.claude/verify.sh` or `.claude/repos.json` orchestrates the same commands → package scripts/Makefile supply concrete commands.** If `verify.sh` differs from CI, say so; never report green against weaker local gates. Never run the same command twice because it appears in two places.

Run gates in order `build → test → lint` (plus `typecheck` when not covered), stopping at the first red. Capture verbose output to a log and surface only the result and failure tail:

```bash
set -o pipefail
cmd 2>&1 | tee /tmp/martin-verify-<repo>-<sha>.log | tail -n 15
```

Use the bundled `verify.sh` template where present (it prints PASS/FAIL/SKIP + log path and checks for tree mutation). Traps to prevent before running:

- `lint` with `--fix`, tests with `-u`/update snapshots, or codegen/build scripts can mutate tracked files. Run the bare command; **check `git status --porcelain` after every gate run** — if it changed, record `TREE MUTATED`, restore only the tool's generated changes if safe, and treat it as a failure.
- Bare `vitest`/`jest --watch` is watch mode; use `vitest run` / `jest --ci`.
- Missing linter is a deliberate visible `SKIP` (build/typecheck may cover type errors); no test script means build/typecheck is the only automated gate; no automated gates means **nothing ran**, never "everything passed".
- `lite` tier: run the project's mandatory CI-equivalent checks that cover the touched area; skip heavyweight extra suites unless risk appears. `standard`/`high-risk`: run the project's full required gates.

## 2. Runtime evidence — only what the change affects

Do not start a server, browser or database for every change. Match the surface:

| Change | Evidence |
|---|---|
| Internal function/service logic | Unit/component tests + typecheck/build; no server/browser required |
| HTTP endpoint/REST behavior | Integration test or real request against local/test service: happy path, validation/auth rejection, observed status/body |
| Auth/session/token | Happy path, invalid/expired/rejected credentials, permission/ownership check |
| UI logic/interaction | Browser flow for the affected path (Playwright/e2e) + relevant screenshot `standard`/`high-risk` |
| Visual/UX change | Screenshot of fixed state; `break-ui` for worst-case data when UI is new/changed |
| Migration/data | Apply on disposable/local test DB, compatibility and rollback plan (high-risk mandatory) |
| Config/docs | Validation/build or link/format check appropriate to the change |

- Test credentials come from project `.env` as `$TEST_USER` / `$TEST_PASS`; if unset and needed, stop and ask. Never hardcode working credentials.
- **Secret hygiene:** before saving any `curl`/HTTP evidence, redact `Authorization`, `Cookie`, `Set-Cookie`, API keys and tokens (`Bearer <redacted>`). Never paste raw session tokens into the state file or PR body. Verify the service points at local/test DB/config, not staging/prod.
- Save compact, reproducible snippets (command + relevant status/body fields); never fabricate output. Full logs stay in `/tmp`, not in context.
- If runtime behavior is not covered (e.g. real reverse proxy), list it under `NOT VERIFIED`.

## 3. Coverage and localisation — scoped, not blanket

- Run coverage only when the project has a command and tier is `standard`/`high-risk` (or the plan asks). Report **diff-level coverage on changed lines** when possible (e.g. `diff-cover`), otherwise changed-file delta — never whole-repo percentage as evidence. If under-covered, state it; do not hide it.
- i18n only when user-facing strings change: scoped per-feature namespace completeness; **never add a global all-locales-match gate**. No hardcoded user-facing strings in touched files.

## 4. One laziness review + conditional reviewers

Re-check stage-1 diagnosis: did the change solve the named problem and avoid building deferred patterns?

Run `ponytail-review` once over the full diff. Expected compact shape:

```text
LAZINESS GATE
  cut: src/auth/wrap.ts   # reimplements existing cookie check
  uncut: 0
```

Cut anything that does not earn its keep now (re-run affected gates/runtime). Then:

1. `python3 martin-ctl.py route` for file/risk triggers.
2. **Reviewer dispatch by tier and trigger:**
   - `lite`: no reviewers unless a new security/data/contract risk appears — report it and escalate tier.
   - `standard`: one independent `code-reviewer` over `git diff <base>...HEAD -U5` + plan/acceptance; add only triggered specialists (`security-reviewer`, `database-reviewer`, language/framework reviewer, `pr-test-analyzer` for new branching logic or ≥40 production lines).
   - `high-risk`: `code-reviewer`, `security-reviewer`, relevant language/framework/database reviewers and `pr-test-analyzer` mandatory.
3. Agents exist only in Claude Code and OpenCode; elsewhere use fallback skills from `../martin-references/skill-routing.md` and say which path you took. Pass reviewers **only the plan/acceptance + `diff -U5` + touched tests**, never conversation history. Require terse findings: `SEVERITY | FILE:LINE | PROBLEM | WHY | FIX`.
4. Apply the design lens yourself from `../martin-references/design-principles.md` (speculative structures, plan deviations, unresolved diagnosis).

**Fix loop (bounded):** fix `CRITICAL`/`HIGH` here, commit the fix, re-run the affected gates **and the affected runtime test** (curl/Playwright) for the changed behavior, then update the certified SHA. Keep `MEDIUM`/`LOW` in `FINDINGS`. If the same failure repeats twice or a design flaw appears, stop and escalate to `martin-plan`/the user — no infinite patch loop.

This is the last stage that may edit code. After the final edit and re-check, the certified state must be committed and clean; any later change invalidates the report and sends the change back here.

## 5. Record durable decisions in this change (replaces any close phase)

Documentation that matters must be part of the PR, not a post-merge ritual. Keep it trigger-driven and terse — no empty ADR, changelog or debt entries.

- For each `Deferred:` item with a **verifiable trigger**:
  - local "when X, do Y" rule → one-line comment at the code site: `// Deferred: <what> until <trigger>` (default, cheap, visible where it matters);
  - architecture, data model, public contract or security boundary → ADR via `architecture-decision-records` in the repo's existing ADR directory (create one only if the project convention already has it);
  - project-wide habit/preference → existing project memory (`ck`) only if already used.
  - No trigger → drop it; do not document a wish.
- Carry `MEDIUM`/`LOW` review findings and related bugs into `FINDINGS` for the PR body; accepted or tracked explicitly (open an issue only when the workflow/plan calls for it). Untracked findings become noise.
- Add rollback/observability notes for hard-to-reverse changes to the state/PR notes. If there is a genuinely reusable lesson, record one concise entry in the project's existing memory/doc convention; `"nothing worth recording"` is a valid, common outcome. Never force a lesson.
- **Commit ordering:** make code and documentation edits first, commit them, then run the final gate/runtime pass on the final code. A docs-only commit made after gates still must be committed before writing `VERIFIED_AT`; record `docs-only` in the report and do not re-run code gates unless generated code/config/tests changed. `VERIFIED_AT` must always point at the final commit `martin-pr` will push.
- Verification here proves local/test behavior only. Do not claim it is deployed or confirmed in production; deployment/rollback execution belongs to CI/deploy tooling, not this workflow.

## 6. Manual test — only when it adds real signal

- `MANUAL REQUIRED`: subjective UX/product decisions, third-party/2FA/real-payment steps, or behavior that cannot be responsibly automated. Present a numbered checklist (URL, login, steps, expected result) and wait for the user's confirmation before stage 4.
- `MANUAL OPTIONAL`: automated evidence covers the behavior; offer a short checklist but do not block.
- `MANUAL NOT APPLICABLE`: internal fix fully covered by tests (common for `lite`).

## 7. Record the verdict

Append/replace the state file's verification section (compact, machine-readable lines; `martin-pr` parses `VERIFIED_AT`). Example:

```text
VERIFIED_AT api=def5678
VERIFY tier=standard gates=build:PASS,test:PASS,lint:SKIP(no-script) runtime=POST/login:401,429 coverage:diff-ok
REVIEWED code-reviewer:clean security-reviewer:skipped(no-trigger)
FINDINGS LOW: extract constant if reused
DOCS docs/decisions/0007-token-rotation.md, src/auth/refresh.ts:42, none-else
MANUAL NOT_APPLICABLE
NOT_VERIFIED real reverse proxy X-Forwarded-For behavior
```

Rules:
- `VERIFIED_AT <repo>=<short-sha>` only for the final clean commit actually checked (including any doc commits); a missing/failed gate means no `VERIFIED_AT` and stop.
- `SKIPPED` gates are visible; a gate that did not run is `NOT VERIFIED`, not silent.
- Report the same compact block to the user and hand off to a fresh session: `/martin-pr <state-file>`.
