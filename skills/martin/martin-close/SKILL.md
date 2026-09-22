---
name: martin-close
description: >
  Stage 5 of the martin workflow. Closes the loop after a change ships: records
  the decisions and the deferred design triggers so they survive, confirms the
  change actually worked in the environment it shipped to, archives the plan,
  and captures anything worth changing next time. Use after a PR is merged or a
  change is deployed, or when the user says "cerra el ciclo", "quedo mergeado",
  "close this out", "post-merge", or invokes /martin-close.
---

# martin-close

Stage 5 of 5. The stage that exists because **nothing else writes anything down.**

Stages 1–4 end at a merged PR, and everything that made the change defensible — why this shape, what was deliberately not built, what would change the answer — evaporates with the conversation. On a team that knowledge survives in other people's heads. Working solo it does not survive anywhere, and in six months the deferred abstraction reads as an oversight rather than a decision.

This stage is short. It is not a retrospective ritual; it is writing down the three things that are expensive to reconstruct.

## 0. Load the shared reference

`../martin-references/design-principles.md` — specifically *Recording a rejected pattern*.

## 1. Rescue the deferred decisions

`martin-plan` produced a **Design notes considered and deferred** list, each entry with a trigger. That list is the single most perishable output of the whole workflow, and the only one with no home.

For each entry, pick one:

| Weight | Where it goes |
|---|---|
| Shapes the codebase — a boundary, a dependency direction, a data model | An ADR. Route to `architecture-decision-records` |
| A local "when X happens, do Y" | A comment at the site, next to the duplication it justifies |
| Project-wide habit or preference | Project memory — route to `ck` or `continuous-learning-v2` |

A deferred pattern recorded **with its trigger** is a decision someone can act on. Recorded without one it is a wish, and it will be reread as sloppiness. If you cannot state the trigger now, that is a signal the deferral was never justified — say so.

## 2. Capture what got deleted

`ponytail-review` and the per-task laziness gate in `martin-work` should have already cut anything that did not earn its keep. Record what they caught, because the pattern of "things this codebase needs cut" is signal for future you — every time you reach for an abstraction that gets caught, it is evidence that the next plan should be more skeptical. The `ponytail-debt` skill exists to harvest this — write the cuts there or in the project log.

## 3. Confirm it actually worked where it shipped

`martin-verify` proved it worked locally. That is not the same claim as it working in the environment users touch.

- Deployed somewhere reachable? Route to `canary-watch` — HTTP checks, console errors, and the specific flow this change touched.
- Is there any signal at all — logs, metrics, error tracking — that would tell you if this broke? If not, that absence is the finding. Route to `observability-and-instrumentation` and say plainly that the change shipped blind.

Report what you checked and what remains unobserved. **"It merged" is not evidence it works.**

## 4. Tidy the paper trail

- Archive the plan or OpenSpec change, following whatever convention the repo already uses for shipped work
- Close the issue with a one-line result, not a restatement of the title
- Delete the merged branch, locally and on the remote
- If `martin-pr` logged MEDIUM/LOW findings that were not fixed, they now have no owner — either open an issue for each or say explicitly that they are accepted

Findings that are neither fixed nor tracked are just noise you paid to generate.

## 5. Capture the one thing worth changing

Exactly one, and only if it is real. Not a ritual — most changes teach nothing and forcing a lesson produces clutter that makes the genuine ones harder to find.

Worth recording:

- a gate that did not exist and should have (a test, a lint rule, a CI step)
- an assumption in the plan that turned out wrong, and what the tell was
- a repeated manual step that wants automating
- a trap in this codebase that cost time and will cost it again

Route to `continuous-learning-v2`, `growth-log` or `knowledge-ops` when the project keeps that kind of log. Otherwise put it in the ADR or the issue and move on.

## 6. Report

```text
RECORDED:   <decisions written down, and where>
DEFERRED:   <patterns still deferred, with their triggers>
CONFIRMED:  <what was checked post-merge>
UNOBSERVED: <what shipped without any signal to tell you if it broke>
TRACKED:    <findings turned into issues, or explicitly accepted>
LEARNED:    <the one thing, or "nothing worth recording">
```

"Nothing worth recording" is a legitimate and common outcome. Write it rather than inventing a lesson.
