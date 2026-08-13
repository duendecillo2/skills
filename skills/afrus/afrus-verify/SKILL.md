---
name: afrus-verify
description: >
  Stage 3 of the afrus issue workflow. Runs the build/test/lint gates from the
  repo registry, checks i18n completeness on frontend work, exercises the
  change against a local API with curl and against the local UI with Playwright,
  then hands the user a manual test checklist. Use after implementing a change,
  or when the user says "verifica", "corre los tests", or invokes /afrus-verify.
  Requires a multi-repo workspace with a .claude/repos.json registry.
---

# afrus-verify

Stage 3 of 4. Prove the change works. Never report a gate as passing unless it actually ran.

## 1. Automated gates

```bash
./.claude/verify.sh                  # auto-selects repos off their base branch or dirty
./.claude/verify.sh <repo> [<repo>]  # explicit
./.claude/verify.sh --coverage <repo>
```

The script reads `.claude/repos.json`, runs build -> test -> lint in order, fails fast, and exits non-zero on failure **or when a repo has no gates at all**. Do not substitute your own commands — the registry encodes real traps:

- **`lint` scripts with `--fix` baked in mutate the working tree.** A gate must not rewrite the code it is judging; call the linter bare instead
- **A bare `vitest` / `jest --watch` test script is watch mode** and hangs forever in a non-tty. Gates need the explicit run form (`vitest run`)
- **Some repos have no linter installed at all.** Then lint is a permanent, deliberate SKIP — record it, do not silently pretend it ran. A `vue-tsc`/`tsc` build step usually already covers typecheck
- **Some repos have no test script.** Build/typecheck is then the only automated gate; say so
- **Some repos automate nothing** (config/infra). These must be verified by hand, and the driver exits non-zero rather than reporting a false pass

If a gate fails, fix it and re-run. Do not proceed to stage 4 with a red gate.

## 2. i18n — frontend only

Check the locales directory recorded in the registry's `i18n` field.

Locales are rarely equally complete — a mature app can have its primary locale at several thousand keys and a secondary one at a fifth of that, deliberately falling back. **A global "all locales must match" gate therefore fails on day one — do not add one.**

The pattern that works is scoped, per-feature completeness specs that run under the normal test command:

```
src/locales/<feature>-locale-completeness.test.ts
```

Each asserts only the namespace its feature owns, so partial locales stay green while new work stays honest.

When your change adds or renames user-facing strings:
1. Add keys to every locale you are responsible for, following the namespace convention already in that file
2. Extend the existing scoped test, or add one for the new namespace, following the same shape
3. Confirm no hardcoded user-facing strings remain in the `.vue` files you touched — they must go through `t()`

## 3. Local API test — any backend change

Start the service locally and exercise the actual endpoint. A passing unit test is not evidence the endpoint works.

Cover the happy path, the failure path from the issue, and validation/auth rejection. Save the calls as reusable `curl` snippets — they go verbatim into the PR's **Tested Locally** section, so they must be pasteable and real.

Record the actual status codes and response bodies you observed. Never fabricate output.

## 4. Local UI test — any frontend change

Run the app locally and drive it with Playwright: reproduce the issue's scenario, confirm the fix, capture a screenshot of the fixed state for the PR.

Test credentials come from the workspace `.env` as `$TEST_USER` / `$TEST_PASS`. Never hardcode a working login in a skill file, a test, or a commit — skill repos get published.

```bash
set -a; . ./.env; set +a   # exposes TEST_USER / TEST_PASS
```

If those vars are unset, stop and ask rather than inlining a literal.

Also check the other locales if you touched i18n, and the responsive breakpoints if you touched layout.

## 5. Hand the user a manual checklist

Playwright is not a substitute for the user's own eyes. Always end with an explicit, numbered manual checklist — the exact URL, the login to use, the steps, and what they should see:

```text
MANUAL TEST — please run this yourself:
  1. Open http://localhost:<port>/<path>
  2. Log in as $TEST_USER
  3. <specific action from the issue>
  Expected: <specific observable result>
```

Wait for their confirmation before stage 4. A change is not verified until the user has seen it work.

## 6. Coverage

Run `--coverage` where the registry records a coverage command. Report the delta for the files you touched — whole-repo percentage is noise.

Target is 80%+ on new code. If you are below it, say so plainly rather than quietly moving on.

## 7. Report

State per repo which gates ran and their result, what was tested by API, what by UI, and what remains unverified. Use the `CLAUDE.md` `VERIFIED:` / `NOT VERIFIED:` format. Honesty here is the whole point of the stage.
