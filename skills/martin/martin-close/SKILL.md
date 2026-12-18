---
name: martin-close
description: >
  Stage 5 of the martin workflow. Optional/conditional close-out after merge or
  deploy: records only decisions with verifiable triggers, distinguishes
  merged/deployed/confirmed/unobserved production state, tracks unfixed
  findings, cleans branches/issues, and captures at most one real lesson.
  Use after a PR merges or a change ships, or when the user says "cerra el
  ciclo", "quedo mergeado", "close this out", "post-merge", or invokes
  /martin-close.
---

# martin-close

Stage 5 of 5. Close the loop only where it adds value. Start from the run-state file and the PR/issue/deploy state; do not reload the whole conversation.

## When to run

- `lite`: optional one-line cleanup only (close issue/delete branch if asked); no ADR, debt log or lesson ritual.
- `standard`: run only if there is a real deferred decision to record, deployed evidence to check, unfixed MEDIUM/LOW findings to track, or cleanup requested.
- `high-risk`: mandatory — including production evidence, rollback/observability check and tracked findings.

**"Nothing worth recording"** is a normal outcome; write it and stop.

## 1. Record only durable decisions

From the state's `Deferred:` entries and PR Design notes, keep only entries with a verifiable trigger:

- Local rule → **one-line comment** at the code site: `// Deferred: <what> until <trigger>`. Default; visible to future agents where it matters.
- Shaping architecture, data model, public contract or security boundary (high-risk) → ADR via `architecture-decision-records`.
- Project-wide habit/preference → project memory (`ck`) only if the project already uses it.

No trigger → not a decision; say so rather than writing docs. Do not create empty entries in `ponytail-debt` just to harvest cuts; record only a cut that teaches a reusable caution.

## 2. Confirm what actually happened where it shipped

Distinguish these states explicitly — never equate merged with working:

```text
MERGED:     <PR merged, commit(s)>
DEPLOYED:   <where it was deployed, or "not deployed / unknown">
CONFIRMED:  <post-deploy evidence: URL/flow/metric/log checked, or "none">
UNOBSERVED: <what shipped without signal to tell if it broke>
```

If a deployed URL/flow is reachable, route to `canary-watch` for targeted HTTP/browser checks. If no logs/metrics/error tracking exist to tell whether it broke, say that plainly; route to `observability-and-instrumentation` only when adding instrumentation is in scope.

## 3. Tidy the paper trail

- Archive the plan/OpenSpec change only if the repo already has that convention.
- Close the issue with a one-line outcome (not a restatement of the title).
- Delete the merged branch locally and on the remote when safe.
- MEDIUM/LOW findings carried in the PR body need an owner: open an issue each or state explicitly that they are accepted. Untracked findings are noise.

## 4. Capture at most one lesson

Only if it is real:

- a missing gate/test/lint/CI check that let a defect through;
- a wrong plan assumption and its tell;
- a repeated manual step worth automating;
- a codebase trap that cost time and will recur.

Where there is project memory (e.g. `ck`) store one concise entry; otherwise put it in the issue/ADR and stop. Forcing a lesson from every change creates clutter that buries real ones.

## 5. Compact report

```text
MERGED:     <repo/branch/PR>
DEPLOYED:   <env or none>
CONFIRMED:  <evidence or none>
UNOBSERVED: <or none>
RECORDED:   <where>
TRACKED:    <findings → issues or accepted>
LEARNED:    <one thing or "nothing worth recording">
```

No fabricated production confirmation. If verification still needs a human, say `CONFIRMED: none (manual check pending)`.
