---
name: martin-verify
description: >
  Stage 3 of the martin workflow. Proves a change works: discovers and runs the
  project's real build/test/lint gates, exercises the change against the running
  service or UI, reports coverage on new code, and hands the user a numbered
  manual checklist. Never reports a gate as passing unless it actually ran.
  Works in any project, with or without a verify script. Use after implementing
  a change, or when the user says "verifica", "corre los tests", "verify this",
  or invokes /martin-verify.
---

# martin-verify

Stage 3 of 5. Prove the change works. **Never report a gate as passing unless it actually ran, in this session, after the last edit.**

## 0. Load the shared reference

`../martin-references/skill-routing.md` — the testing and security rows decide what evidence this stage owes.

## 1. Find the real gates

In order of authority:

1. `./.claude/verify.sh` or an equivalent driver the project already has — use it, do not substitute your own commands
2. `.claude/repos.json`, when present, records the gate commands per repo
3. Otherwise discover them: `package.json` scripts, `Makefile`, `CONTRIBUTING.md`, and the CI workflow — **CI is the authority**, because it is what actually gates a merge

State where the commands came from. Never invent `npm test` as a default.

### Traps worth knowing before you run anything

- **A `lint` script with `--fix` baked in mutates the working tree.** A gate must not rewrite the code it is judging — call the linter bare.
- **A bare `vitest` / `jest --watch` script is watch mode** and hangs forever in a non-tty. Use the explicit run form (`vitest run`).
- **No linter installed** is a permanent, deliberate SKIP. Record it. A `tsc` / `vue-tsc` build step usually already covers typecheck.
- **No test script** means build/typecheck is the only automated gate. Say so plainly.
- **Nothing automated at all** (config/infra repos) means the change must be verified by hand — and "nothing ran" is never reported as "everything passed".

Run build -> test -> lint, fail fast. A red gate blocks stage 4. Fix and re-run; route to `build-error-resolver` when a build error is opaque.

## 2. Exercise the change for real

A passing unit test is not evidence that the endpoint or the screen works.

**Backend change** — start the service and call the actual endpoint. Cover the happy path, the failure path from the request, and validation/auth rejection. Save the calls as pasteable `curl` snippets; they go verbatim into the PR's *Tested Locally* section. Record the status codes and bodies you actually observed. **Never fabricate output.**

**Frontend change** — run the app and drive the real flow. Route to `e2e-testing` for Playwright structure, and to `browser-testing-with-devtools` when you need runtime evidence: console errors, network payloads, computed styles. Capture a screenshot of the fixed state for the PR.

Test credentials come from the project `.env` as `$TEST_USER` / `$TEST_PASS`:

```bash
set -a; . ./.env; set +a
```

If those are unset, **stop and ask**. Never hardcode a working login into a skill, a test, or a commit — these files get published.

## 3. Localisation, when the change touches user-facing strings

Locales are rarely equally complete — a mature app can have its primary locale at thousands of keys and a secondary at a fifth of that, deliberately falling back. **A global "all locales must match" gate therefore fails on day one. Do not add one.**

What works is scoped, per-feature completeness tests that run under the normal test command, each asserting only the namespace its feature owns. When your change adds or renames strings: add the keys to the locales you own, extend or add the scoped test, and confirm no hardcoded user-facing strings remain in the files you touched.

## 4. Coverage

Where the project has a coverage command, run it and report the delta **for the files you touched**. Whole-repo percentage is noise.

If new code is under-covered, say so plainly rather than quietly moving on. Route to `pr-test-analyzer` (agent) or `test-driven-development` to decide whether the gap is behavioural or cosmetic.

## 5. Re-check the diagnosis

Stage 1 named specific problems and deferred specific patterns. Confirm the change actually resolved what it claimed to, and that no deferred pattern got built anyway during implementation.

Then run `ponytail-review` against the full diff (one-line-per-finding pass) **before** the deeper review agents. The order matters: over-engineering findings are easier to spot when read as a flat list, and they tend to color how the rest of the review reads. Expected output shape:

```
LAZINESS GATE
  cut: src/auth/wrap.ts          # re-implements httpOnly cookie check
  cut: src/config/extras.yaml    # keys with no consumer
  uncut: 0
  deferred from stage 1: 0
```

Anything in `cut` either gets deleted before stage 4 or moves to **Findings** in the PR with a justification, the same way MEDIUM/LOW review notes do. `ponytail-review` is the diff-level pass; `ponytail` (no `-review`) is the per-task gate that already fired in `martin-work`. Both belong in the loop.

The `code-simplifier` agent applies the same pressure to a PR-sized change.

## 6. Hand the user a manual checklist

Automation is not a substitute for the user's own eyes. Always end with an explicit, numbered checklist — the exact URL, the login, the steps, the expected result:

```text
MANUAL TEST — please run this yourself:
  1. Open http://localhost:<port>/<path>
  2. Log in as $TEST_USER
  3. <specific action from the request>
  Expected: <specific observable result>
```

Wait for their confirmation before stage 4. **A change is not verified until the user has seen it work.**

## 7. Report honestly

```text
VERIFIED:     <gate, command, result — one line each>
NOT VERIFIED: <what was not covered, and why>
SKIPPED:      <gates that genuinely do not exist here>
```

Honesty here is the entire point of the stage. A gate you did not run is `NOT VERIFIED`, not a silent omission.
