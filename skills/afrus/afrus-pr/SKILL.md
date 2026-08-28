---
name: afrus-pr
description: >
  Stage 4 of the afrus issue workflow. Re-runs the verification gates, runs
  code review agents, then asks permission before pushing and opens PRs against
  the correct base branch with the team's structured comment format. Use when
  the user says "hace el PR", "abri el pull request", or invokes /afrus-pr.
  Never pushes or opens a PR without explicit approval. Only applies inside the
  multi-repo workspace with a .claude/repos.json registry.
---

# afrus-pr

Stage 4 of 4. Two hard gates: **before push** and **before opening the PR**. Neither is optional.

## 1. Re-verify from scratch

Work may have drifted since stage 3. Run the gates again, do not trust earlier output:

```bash
./.claude/verify.sh <repo> [<repo>]
```

A red gate blocks the PR. No exceptions.

## 2. Review

Run against the diff, in parallel where independent:

- `code-reviewer` — every change
- `vue-reviewer` — any `.vue` or Vue-adjacent change
- `typescript-reviewer` — TS changes
- `go-reviewer`, `python-reviewer`, etc. as the stack dictates
- `security-reviewer` — auth, user input, DB queries, file paths, external calls, payments
- `pr-test-analyzer` — coverage on the new code

Fix CRITICAL and HIGH before opening. Report MEDIUM and LOW in the PR's **Findings** section rather than silently dropping them.

## 3. Archive the OpenSpec change

If stage 1 created `openspec/changes/<slug>/`, move it to the archived location the repo already uses for shipped changes, following the convention of existing entries. Skip this and `changes/` accumulates indefinitely — check whether the repo has already drifted that way.

## 4. GATE — ask before pushing

Show the user, per repo: branch name, base branch (quoted from `repos.json`), commit list, and diffstat.

**Ask permission to push. Wait for an explicit yes.** Then:

```bash
git -C <dir> push -u origin <branch>
```

## 5. GATE — ask before opening the PR

Draft the full PR body and show it to the user first. Open only after approval.

```bash
gh pr create --repo <slug> --base <base-from-registry> --title "<title>" --body "<body>"
```

Base branch comes from `repos.json`, never from `gh`'s default. `origin/HEAD` is a stale local cache and is wrong in a meaningful fraction of repos — trusting it silently targets a dead branch.

Where a registry entry records a second live base, confirm which one to use with the user instead of assuming the default.

## 6. PR body format

```markdown
cc @<reviewer>

## What was done? (changes)
<per repo, what changed and where>

## Why was it done?
<the problem, linked to the issue>

Closes #<N>

## Tested Locally
<API: the actual curl commands and observed status codes, for backend changes>
<UI: the Playwright flow and screenshots, for frontend changes>
<both, for a full feature>

## Findings
<anything relevant discovered: related bugs, dead code, wrong assumptions, MEDIUM/LOW review notes>

## Open questions
<decisions the reviewer should weigh in on; "none" if genuinely none>
```

Add for frontend changes: screenshots of the fixed state. Add for risky changes: a short **Risks / rollback** section.

## 7. Cross-link multi-repo PRs

When an issue spans repos, each PR body must link its siblings ("Backend counterpart: <url>"). Open them all, then edit in the cross-links once every URL exists.

## 8. Never auto-create a PR

Opening a PR is always a separate, explicit instruction. Finishing a push is **not** permission to open a PR. If the user only asked you to push, stop after pushing and say the branch is ready.
