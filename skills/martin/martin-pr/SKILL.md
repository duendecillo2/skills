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

Helper: `../martin-references/scripts/martin-ctl.py`. Read only the run-state file from stage 3 — not the prior conversation.

## 1. Validate the certified state (no gates, no reviewers)

Run the deterministic pre-PR check with the state file path:

```bash
python3 <skill-dir>/../martin-references/scripts/martin-ctl.py pre-pr --state <state-file>
```

It verifies, per repo: clean working tree, `HEAD` matches the `VERIFIED_AT <repo>=<sha>` line in the state file, `git fetch` succeeds, and the base branch (`origin/<base>`) has not advanced over touched files. It reports `base_drift=none|disjoint|overlap|...`.

- `pre_pr=BLOCKED` (dirty tree, missing/mismatched `VERIFIED_AT`, fetch failure, `overlap` drift, unrelated history, missing base ref): **stop and send the change back to `martin-verify`** (or resolve the user's dirty tree first). Do not run gates or reviews here, and do not push.
- `base_drift=disjoint`: base advanced only in files this change does not touch — note it in the PR and continue. `overlap`: rebase onto the base and return to `martin-verify` (new SHA needs certification).
- No verification report? Stop — `martin-verify` must run first.

Base branch comes from the registry/state; if it was derived from an ambiguous source, confirm with the user before pushing. Never rely on `gh`'s default (`origin/HEAD`).

## 2. GATE — ask before pushing

Show the user per repo: branch name, base branch and source, commit list, diffstat, and the `pre_pr=ok` result. **Ask permission to push. Wait for an explicit yes.**

```bash
git -C <dir> push -u origin <branch>
```

## 3. GATE — ask before opening the PR

Draft the full PR body from the state's verification evidence and show it first. Open only after explicit approval.

```bash
gh pr create --repo <slug> --base <base> --title "<title>" --body "<body>"
```

Never use `gh`'s default base. Cross-link sibling PRs in multi-repo changes after all URLs exist ("Backend counterpart: <url>").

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

Add screenshots for frontend changes and a **Risks / rollback** section for anything hard to reverse (migrations, backfills, config, auth/payments). Follow the repo's PR template where it exists.

## 5. Never auto-create a PR

Opening a PR is a separate explicit instruction. If the user only approved pushing, stop after the push and say the branch is ready. If the user chose a `lite` change that only needed a push, do not invent a PR.

## 6. Hand off

There is no fifth stage. Durable decisions, ADRs, deferrals and findings already live in the documented commits and PR body from `martin-verify`; do not create a separate post-merge documentation ritual. Issue closure comes from `Closes #<N>`, and branch cleanup should be repo automation (auto-delete head branch on merge). Post-deploy observation belongs to the deploy/CI/canary system, not to this workflow; never claim production was verified from a merge.

Report back: branch, commit(s), PR URL (if opened), base drift note, and the durable-doc paths (if any).
