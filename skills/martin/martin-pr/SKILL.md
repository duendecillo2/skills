---
name: martin-pr
description: >
  Stage 4 of the martin workflow. Re-runs the gates from scratch, dispatches the
  review agents that match the diff (falling back to review skills where agents
  are unavailable), then asks permission before pushing and asks again before
  opening the PR. Writes a structured PR body with the real test evidence. Works
  in any project, single-repo or multi-repo. Use when the user says "hace el PR",
  "abri el pull request", "open the PR", or invokes /martin-pr. Never pushes or
  opens a PR without explicit approval.
---

# martin-pr

Stage 4 of 5. Two hard gates: **before push** and **before opening the PR**. Neither is optional.

## 0. Load the shared reference

`../martin-references/skill-routing.md` — the agent table decides who reviews this diff.

## 1. Re-verify from scratch

Work drifts. Stage 3's output is not evidence about the code as it stands now.

Run the gates again, with the same commands `martin-verify` established. A red gate blocks the PR. No exceptions.

## 2. Review the diff

Dispatch in parallel, driven by the agent table in the routing reference. Always `code-reviewer`; then the language, framework, database and security reviewers the diff actually triggers; plus `pr-test-analyzer` for new behavior.

**Agents install only for Claude Code and OpenCode.** Codex and Copilot use incompatible agent formats, so there the fallback skills in that table do the job instead. Either way, **say which path you took** — a review stage that silently did nothing is the worst outcome available here.

Then apply the design lens yourself, from `../martin-references/design-principles.md`:

- Did anything speculative get built? Check the diff against the *Reject on sight* list.
- Did a deferred pattern get built anyway? That is a plan deviation, and it gets reported.
- Did the change resolve the problem stage 1 diagnosed, or route around it?

Fix **CRITICAL** and **HIGH** before opening. Report **MEDIUM** and **LOW** in the PR's *Findings* section rather than silently dropping them.

## 3. Tidy up

- Archive the plan/OpenSpec change if the project has an archive convention, following existing entries
- Route to `refactor-cleaner` if the change left dead code behind
- Confirm no debugging leftovers: stray logs, `.only` on a test, commented-out code, a hardcoded credential

## 4. GATE — ask before pushing

Show the user, per repo:

- branch name
- base branch, **quoting where it came from** (registry, or recent merged PRs)
- commit list
- diffstat

**Ask permission to push. Wait for an explicit yes.**

```bash
git -C <dir> push -u origin <branch>
```

## 5. GATE — ask before opening the PR

Draft the full PR body and show it first. Open only after approval.

```bash
gh pr create --repo <slug> --base <verified-base> --title "<title>" --body "<body>"
```

The base comes from the registry or from what merged PRs actually target — **never from `gh`'s default**, which follows `origin/HEAD` and silently targets a dead branch in a meaningful fraction of repos.

## 6. PR body

```markdown
## What was done?
<per repo, what changed and where>

## Why?
<the problem, linked to the request>

Closes #<N>

## Design notes
<principles applied, with evidence — and patterns deferred, with their triggers>

## Tested Locally
<API: the actual curl commands and observed status codes>
<UI: the flow driven and the screenshots captured>

## Findings
<related bugs, dead code, wrong assumptions, MEDIUM/LOW review notes>

## Open questions
<decisions the reviewer should weigh in on; "none" if genuinely none>
```

Add screenshots for frontend changes. Add a **Risks / rollback** section for anything hard to reverse — migrations, data backfills, config changes, anything touching auth or payments.

Follow the project's own PR template where it has one; these headings are the fallback, not a mandate.

## 7. Cross-link related PRs

When work spans repos, each PR body links its siblings ("Backend counterpart: <url>"). Open them all, then edit in the cross-links once every URL exists.

## 8. Never auto-create a PR

Opening a PR is always a separate, explicit instruction. **Finishing a push is not permission to open a PR.** If the user only asked you to push, stop after pushing and say the branch is ready.

## 9. Hand off

Once the PR is merged, `martin-close` records the decisions and the deferred triggers, confirms the change works where it shipped, and clears the paper trail. The *Design notes* section of this PR body is its input — without that stage it is the last place that reasoning exists.
