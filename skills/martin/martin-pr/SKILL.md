---
name: martin-pr
description: >
  Stage 4 of the martin workflow. Publishes only the state certified by
  martin-verify: validates clean tree, exact verified commits and base-branch
  drift, then asks permission before pushing and again before opening the PR.
  Never re-runs gates or reviewers. Use when the user says "hace el PR",
  "abri el pull request", "open the PR", or invokes /martin-pr.
---

# martin-pr

Stage 4 of 4. This stage **only validates the handoff, pushes and opens the PR**. Two hard gates: before push and before opening the PR. Neither is optional.

Helper: `../martin-references/scripts/martin-ctl` (Rust binary built by `install.sh`). Read only the run-state file from stage 3 — not the prior conversation.

## 1. Validate the certified state (no gates, no reviewers)

Run the deterministic pre-PR check with the state file path:

```bash
<skill-dir>/../martin-references/scripts/martin-ctl pre-pr --state <state-file>
```

It validates per repo: clean working tree, `CODE_VERIFIED_AT` and `VERIFIED_AT` ownership by the helper, `HEAD` equals `VERIFIED_AT`, any gap between `CODE_VERIFIED_AT..VERIFIED_AT` is docs-only, tier coherence against actual changed paths, `git fetch`, and **real base mergeability** (`git merge-tree --write-tree`, not just file overlap). It reports `base_drift=none|mergeable|conflict|...`, `base_warning=...`, `cert=ok|docs-only|...`, and `tier=...(ok|mismatch-...)`.

- `pre_pr=BLOCKED` (dirty tree, `code-changed-after-verify`, missing/mismatched `VERIFIED_AT`/`CODE_VERIFIED_AT`, `tier mismatch`, fetch failure, `base_drift=conflict`/unrelated history/missing base ref): **stop and send the change back to `martin-verify`** (or fix the dirty tree first). Do not run gates or reviews here, and do not push.
- `base_drift=none|mergeable`: continue; if `mergeable`, note `base_drift=mergeable` and any `base_warning` (lockfile/shared contract/base touched) in the PR — semantic compatibility is checked by the PR's CI. `conflict`: rebase onto the new base and return to `martin-verify`; the old SHA certification is no longer valid.
- `tier mismatch`: update the tier in the state to the required tier (often `high-risk`), tell the user, and re-run verification/evidence for that tier before returning here.
- `cert=docs-only` is valid: docs-only commits were certified by `martin-ctl certify`; no gates need re-running. No verification report or hand-written `VERIFIED_AT`? Stop — `martin-verify` must produce it first.

Base branch comes from the registry/state per repo; if ambiguous, confirm with the user before pushing. Never rely on `gh`'s default (`origin/HEAD`).

## 2. GATE — ask before pushing

Show the user per repo: branch name, base branch and source, commit list, diffstat, `base_drift`/`base_warning`, and the `pre_pr=ok` result. **Ask permission to push. Wait for an explicit yes.**

```bash
git -C <dir> push -u origin <branch>
```

Idempotence: if `pushed_sha <repo>=<sha>` in the state already matches `HEAD`, or `git ls-remote --heads origin <branch>` shows the same SHA, skip the push instead of asking/re-pushing. After a successful push record `pushed_sha <repo>=<sha>` in the state (one compact line).

## 3. GATE — ask before opening the PR

Draft the full PR body from the state's verification evidence and show it first. Open only after explicit approval.

```bash
gh pr create --repo <slug> --base <base> --title "<title>" --body "<body>"
```

- Idempotence: if `pr_url <repo>=<url>` is already in the state, or `gh pr list --head <branch> --repo <slug>` finds an open PR, report/update that PR instead of creating a duplicate and do not ask for PR-creation approval again. After creation record `pr_url <repo>=<url>` in the state.
- Never use `gh`'s default base.
- **Multi-repo:** before creating anything, state the publication plan explicitly in Gate 2: the PRs for repos A and B will be opened, then `gh pr edit` will cross-link them once every URL exists (e.g. "Backend counterpart: <url>"). If one PR exists already, reuse its URL and still edit the sibling.

## 4. PR body (keep compact; use verified evidence only)

```markdown
## What was done?
<per repo, what changed and where>

## Why?
<problem, linked request> — Closes #<N>

## Design notes
<only real principles applied/deferred with triggers>

## Tested Locally
<commands + observed statuses/flows; secrets redacted; link screenshots if UI>

## Findings
<MEDIUM/LOW + related bugs; or "none">

## Open questions
<or "none">
```

Add screenshots for frontend changes and a **Risks / rollback** section for anything hard to reverse (migrations, backfills, config, auth/payments). For `high-risk`, include the mandatory **Observability / rollback** line from `martin-verify`: what log/metric/endpoint to watch after merge and how to revert. Follow the repo's PR template where it exists.

## 5. Never auto-create a PR

Opening a PR is a separate explicit instruction. If the user only approved pushing, stop after the push and say the branch is ready. If the user chose a `lite` change that only needed a push, do not invent a PR.

## 6. Hand off

There is no fifth stage. Durable decisions, ADRs, deferrals and findings already live in the documented commits and PR body from `martin-verify`; do not create a separate post-merge documentation ritual. Issue closure comes from `Closes #<N>`, and branch cleanup should be repo automation (auto-delete head branch on merge). Post-deploy observation belongs to the deploy/CI/canary system, not to this workflow; never claim production was verified from a merge.

Report back: branch, commit(s), PR URL (if opened), base drift note, and the durable-doc paths (if any).
