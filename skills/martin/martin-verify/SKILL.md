---
name: martin-verify
description: >
  Stage 3 of 4 of the martin workflow. Proves an approved change works with the
  minimum evidence its risk tier requires: runs mandatory gates through the
  deterministic helper, exercises only affected runtime/UI behavior, checks
  diff coverage, runs one consolidated review pass (plus triggered specialists),
  records durable decisions in the same change and certifies exact commits.
  Never reports a gate as passing unless it ran. Use after implementing a
  change, or when the user says "verifica", "corre los tests", "verify this",
  or invokes /martin-verify.
---

# martin-verify

Stage 3 of 4. This is the **single owner** of gates, coverage, review and durable-decision documentation. There is no fifth close stage: durable decisions are committed here so they enter the same PR. `martin-pr` publishes the certified state and re-runs none of it. **Never report a gate as passing unless it actually ran in this session after the last edit.**

Helper: `../martin-references/scripts/martin-ctl` (Rust binary built by `install.sh`). Start from the run-state file `.claude/runs/<target-branch-slug>.md` in a fresh session; read only that file, the diff and files needed for failures.

## 0. Establish state and tier

```bash
<skill-dir>/../martin-references/scripts/martin-ctl context --root <workspace>
```

- Confirm each repo is clean/committed (`dirty=no`); if dirty, stop and ask. Read `tier`, `target_branch` and per-repo base from the state.
- Re-check actual changed paths before review: `martin-ctl route --diff --root <workspace>`. If the diff unexpectedly touches auth/security/migrations/payments/PII/contracts or another high-risk trigger that is not reflected in the tier, update the state tier and tell the user before continuing (`lite`/`standard` must not certify a high-risk diff).

## 1. Gates — authoritative, deterministic, compact

Authority: **CI defines the required merge checks; `.claude/verify.sh` / `.claude/repos.json` orchestrates the same commands; package/Makefile scripts provide concrete commands.** If the local driver differs from CI, report the discrepancy; never certify green local checks as satisfying stronger CI checks. Never run one command twice because it appears in two places.

Run the deterministic gate runner; it writes the certification lines for you:

```bash
<skill-dir>/../martin-references/scripts/martin-ctl verify --state <state-file>
```

It runs each repo's gates in order (`build → test → lint`; `--coverage` adds the registry coverage command), keeps full logs in `/tmp/martin-verify/<branch-slug>/<repo>/`, prints only PASS/FAIL/SKIP and failure tails, and checks `git status --porcelain` after each gate. **Never hand-write `CODE_VERIFIED_AT`, `VERIFIED_AT` or `VERIFY` lines** — only this helper owns them.

Gate statuses follow this taxonomy:

| Status | Meaning |
|---|---|
| `PASS` / `FAIL` | Ran and passed/failed |
| `NOT_APPLICABLE` | This check does not apply to this change (e.g. i18n with no strings) |
| `SKIP` | Tool/command does not exist here (visible, deliberate; e.g. no linter) |
| `NOT_RUN` | Mandatory check was not executed — blocks certification |
| `NOT_VERIFIED` | No sufficient evidence to certify |

VERIFIED requires every mandatory applicable check to pass; optional checks may be `NOT_APPLICABLE`/`SKIP` with a reason. **Local verification is not remote CI:** record `CI_REMOTE: PENDING|PASS|FAIL` separately; `VERIFIED_AT` certifies local evidence only.

Traps the helper checks (keep them in mind when configuring the registry or reading failures):

- `lint --fix`, `test -u` snapshots and codegen can mutate tracked files; the helper fails if the tree changes. A gate must not rewrite the code it judges.
- Bare `vitest`/`jest` watch mode hangs in a non-tty — use `vitest run` / `jest --ci`.
- A missing linter is `SKIP`; no tests means build/typecheck is the only automated gate; no automated gate means `NOT_RUN`/manual evidence, never “all passed”.
- `.claude/repos.json` is the source of commands; if absent, the helper falls back to `.claude/verify.sh` or `package.json` scripts (`build`, `test`, `lint`). Add a registry for traps/exceptions.

### Deterministic parallel execution — use every core with xargs

Independent, deterministic work should fan out across CPU cores with `xargs`:

```bash
JOBS=$(getconf _NPROCESSORS_ONLN 2>/dev/null || nproc 2>/dev/null || echo 4)
find <paths> -print0 | xargs -0 -n1 -P "$JOBS" <command>
```

Keep per-item logs (no interleaved stdout) and fail if any item fails. Do **not** parallelize ordered gates inside one repo (`build → test → lint` are sequential), commands sharing a database/service/port/fixture, or writers to the same files. Use NUL-delimited lists (`-print0` / `-0`) and quote paths. Multi-repo verification can run independent repos in parallel; single-repo checks run sequentially.

## 2. Runtime evidence — only the affected surface

A passing unit test is not evidence the endpoint or screen works; do not launch a server/browser for every change.

| Change | Evidence |
|---|---|
| Internal function/service logic | Unit/integration tests + typecheck/build |
| HTTP endpoint/REST behavior | Real/integration request against local/test service: happy path, validation and auth rejection, observed status/body |
| Auth/session/token | Happy path, invalid/expired/rejected credentials, permission/ownership check |
| UI logic/interaction | Browser flow for the affected path (Playwright/e2e) + screenshot for `standard`/`high-risk` |
| Visual/UX change | Screenshot of fixed state; `break-ui` for worst-case data when UI is new/changed |
| Migration/data | Apply on disposable/local test DB, compatibility and rollback plan (`high-risk` mandatory) |
| Config/docs | Validation/build or link/format check appropriate to the change |

- Credentials from `.env` as `$TEST_USER`/`$TEST_PASS`; if needed and unset, stop and ask. Never hardcode working credentials.
- **Secret hygiene:** before saving any HTTP/curl evidence, redact `Authorization`, `Cookie`, `Set-Cookie`, API keys/tokens (`Bearer <redacted>`), sensitive **query params** (`token`, `code`, `api_key`, `sig`, `key`) and sensitive **JSON body fields** (`password`, `access_token`, `refresh_token`, `secret`, `token`). Never paste raw tokens into the state file or PR body. Confirm the service uses local/test DB and config, not staging/prod.
- Save compact reproducible snippets (command + observed status/fields), never fabricate output. Full logs stay under `/tmp/martin-verify/...`, not in context.
- List uncovered behavior (e.g. real reverse proxy) under `NOT_VERIFIED`.

## 3. Coverage and localisation — scoped, not blanket

- Coverage only when the project has a command and tier is `standard`/`high-risk` (or plan asks). Report **diff-level coverage on changed lines** when possible (`diff-cover` or equivalent), otherwise changed-file delta — never whole-repo percentage as evidence. State gaps plainly.
- i18n only when user-facing strings change: per-feature/namespace completeness in the normal test command; never add a global all-locales-match gate. No hardcoded user-facing strings in touched files.

## 4. Review — one consolidated pass, triggered specialists

Re-check stage-1 diagnosis: did the change solve the named problem and avoid deferred patterns?

**Review depth by tier:**

- **`lite`:** no reviewer unless a new risk trigger appears; if it does, report it and escalate the tier.
- **`standard`:** one independent `code-reviewer` over `git diff <base>...HEAD -U5` + acceptance criteria, with the minimalism/ponytail questions **folded into the same review** (no separate `ponytail-review` invocation): correctness/regressions, acceptance criteria, missing tests, unnecessary complexity/abstractions, scope violations. Add a specialist only for an actual risk domain present in the diff (`security-reviewer` for auth/secrets/input/payments/PII; `database-reviewer` for SQL/schema/migrations; language/framework reviewer for non-trivial stack behavior; `pr-test-analyzer` for new complex branching or a coverage gap — not a line-count threshold).
- **`high-risk`:** `code-reviewer` plus a separate `ponytail-review` pass, plus the specialists for the risk domains actually touched (auth does not automatically need a database reviewer). `security-reviewer` is mandatory when security triggers apply.

1. Run `martin-ctl route --diff` for the actual files/risk triggers.
2. Agents exist only for Claude Code/OpenCode; elsewhere fall back to the skills in `../martin-references/skill-routing.md` and say which path you took.
3. Give reviewers **only acceptance criteria + `diff -U5` + touched tests**, never prior conversation history. Require terse findings: `SEVERITY | FILE:LINE | PROBLEM | WHY | FIX`.
4. Apply the design lens yourself from `../martin-references/design-principles.md` (replace/duplicate question, speculative structures, plan deviations).

**Fix loop (bounded):** fix `CRITICAL`/`HIGH`, commit with explicit paths (`git add <path>...`, never `git add -A`/`.`), then re-run the affected gates and runtime test. Run `martin-ctl verify` again after any code change so the certified SHA is the new code. Keep `MEDIUM`/`LOW` in `FINDINGS`. If the same failure repeats twice or a design flaw appears, stop and escalate to `martin-plan`/the user — no infinite loop.

## 5. Durable decisions in the same change (replaces any close phase)

Documentation that matters belongs in the PR, not a post-merge ritual. Keep it trigger-driven and terse; no empty ADRs, changelogs or debt entries.

- For each `Deferred:` item with a **verifiable trigger**:
  - local rule → one-line comment at the code site: `// Deferred: <what> until <trigger>`. This is a code edit: make it **before** the final `martin-ctl verify` run.
  - architecture/data/public-contract/security-boundary decision → ADR via `architecture-decision-records` in the repo's existing ADR convention (create a directory only if the project already uses one).
  - project-wide habit/preference → existing project memory (`ck`) only if already in use.
  - No trigger → drop it.
- Carry `MEDIUM`/`LOW` findings and related bugs into `FINDINGS` for the PR; track or explicitly accept them.
- For `high-risk`, include a mandatory **Observability / rollback** line: what log/metric/endpoint to watch after merge and how to revert. Put rollback/observability notes in the state and PR body.
- Capture at most one real reusable lesson in the project's existing memory/doc convention; `"nothing worth recording"` is valid. Never force lessons.
- **Code vs docs commits:** after the final code/documentation-with-code edits, run `martin-ctl verify` on the final code commit (`CODE_VERIFIED_AT`). A later **docs-only** commit (only `*.md` or `docs/`) may be certified without re-running gates:
  ```bash
  <skill-dir>/../martin-references/scripts/martin-ctl certify --state <state-file>
  ```
  `certify` verifies that `CODE_VERIFIED_AT..HEAD` changes only docs and advances `VERIFIED_AT`; any code/config/generated/test change is blocked and requires `verify` again. `VERIFIED_AT` must always equal the final commit `martin-pr` pushes.
- Verification proves local/test behavior only. Do not claim deployment or production confirmation; deployment, rollback execution and post-deploy observation belong to CI/deploy tooling.

## 6. Manual test — only when it adds real signal

- `MANUAL REQUIRED`: subjective UX/product decisions, third-party/2FA/real-payment steps, or behavior that cannot be responsibly automated. Present a numbered checklist (URL, login, steps, expected) and wait for confirmation before stage 4.
- `MANUAL OPTIONAL`: automated evidence is strong; offer checklist but do not block.
- `MANUAL NOT APPLICABLE`: internal fix covered by tests (common for `lite`).

## 7. Record the verdict

The helper already wrote `CODE_VERIFIED_AT`, `VERIFIED_AT` and `VERIFY` lines. Append only compact model-owned lines to the state file — no logs, diffs or verbose findings (state cap ~60–80 lines):

```text
REVIEWED <reviewer/fallback>:<clean|findings>
FINDINGS <MEDIUM/LOW summary or "none">
DOCS <paths or "none">
MANUAL <REQUIRED|OPTIONAL|NOT_APPLICABLE>
CI_REMOTE <PENDING|PASS|FAIL>
NOT_VERIFIED <uncovered behavior or "none">
```

Rules:
- `VERIFIED_AT <repo>=<short-sha>` exists only when the helper ran gates successfully on a clean tree; missing/failed gates mean no certification and stop.
- `CODE_VERIFIED_AT` is the last commit whose code passed gates; `VERIFIED_AT` may advance above it only via `certify` after docs-only commits. Never edit these lines by hand.
- Report the compact block and hand off in a fresh session: `/martin-pr <state-file>`.
