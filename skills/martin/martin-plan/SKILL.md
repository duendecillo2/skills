---
name: martin-plan
description: >
  Stage 1 of the martin workflow. Turns a request — a GitHub issue, a ticket, or
  a plain description — into an approved plan: reads the request exhaustively,
  traces the real execution path, analyses the design with SOLID/GRASP/Clean Code
  as a diagnostic lens, and produces a TDD-ordered task list. Stops for approval
  before any code is written. Works in any project, single-repo or multi-repo,
  with or without an issue tracker. Use when the user gives an issue number, a
  URL, or describes work to do, says "plan", "planea", "analiza el issue N",
  "que habria que hacer", or invokes /martin-plan.
---

# martin-plan

Stage 1 of 5: `martin-plan` -> `martin-work` -> `martin-verify` -> `martin-pr` -> `martin-close`.

Produce a plan the user approves. **Write no implementation code in this stage.**

## 0. Load the shared references

Both, before anything else:

- `../martin-references/design-principles.md` — how design vocabulary is used here
- `../martin-references/skill-routing.md` — which catalog skill to load for what

## 1. Establish context

Detect, do not assume. Report what you found in one line each.

| Question | How to answer it | If absent |
|---|---|---|
| One repo or several? | Look at the working directory and its siblings | Assume single repo |
| Is there a registry? | `.claude/repos.json` | Read base branch per repo from `gh pr list --state merged --limit 8 --json baseRefName`, and say you are doing so |
| Base branch? | Registry first, then recent merged PRs | Never trust `origin/HEAD` — it is a stale local cache and is wrong often enough to matter |
| Spec convention? | `openspec/`, `docs/adr/`, `CONTEXT.md`, existing plan files | Write the plan as markdown in the conversation; do not invent a directory convention |
| House rules? | `CLAUDE.md`, `AGENTS.md`, `CONTRIBUTING.md` | Follow what the existing code does |

None of these are required. A missing registry is a fact to state, not a reason to stop.

## 2. Read the request exhaustively

**From an issue:**

```bash
gh issue view <N> --repo <slug> --comments
```

Read every comment, not just the body — the actual requirement is in a comment more often than anyone admits. Follow linked issues and PRs. Note screenshots and error output.

**From a description:** treat the user's message as the body, and ask for the parts an issue would have had.

Either way, state back:

- the reported symptom, verbatim where wording matters
- expected vs actual behavior
- reproduction steps, if any
- acceptance criteria, explicit or implied
- which areas of the codebase are likely affected

If the request is ambiguous on a point that changes the design, **ask now**. Do not invent requirements.

## 3. Trace the code

Read the actual execution path, top to bottom. Do not reason from file names — a file called `validator.ts` is evidence of nothing.

State findings in the repo's own vocabulary, and cite `file:line` for every claim. A finding without a citation is a guess.

Route to `codebase-onboarding` or the `code-explorer` agent when the repo is unfamiliar.

## 4. Analyse the design

This is the stage's real work. Apply `design-principles.md`:

1. **Load the laziness gate**, first — `ponytail`. Ask the question it exists to ask of the whole work, not of pieces: *does this task need to exist at all, and what is the smallest correct change?* A feature whose value is unclear, a migration that re-shapes a table nobody queried badly, an abstraction to satisfy a diagram — all of these default to "delete", with the burden of proof on writing them.
2. **Name what is wrong**, with evidence. "`OrderService` changes for both pricing and notification reasons — SRP, see `order.service.ts:40` and `:210`." Coupling and cohesion claims must point at the diff or the imports.
3. **Run the gate** on anything you are tempted to introduce. Three questions, answered in writing. No answer to "what exists today that this removes?" means it does not get built.
4. **Record what you deferred**, with the trigger that would change the answer.

Route to `ponytail-review` and `karpathy-guidelines` for the same question applied at a lower level — across variations of the same idea, or against over-engineering vocabulary.

The plan's default shape is the smallest change that satisfies the tests. Everything beyond that has to argue for itself.

## 5. Route to the catalog

Walk the routing table against what this change will touch and **name the skills you loaded**. The security trigger list is not a judgment call — if the change touches auth, user input reaching a query or path, secrets, uploads, outbound URLs, payments, or personal data, `security-and-hardening` (and `django-security` in a Django project) gets read at plan time, not at review time.

## 6. Write the plan

Match the repo's convention if it has one (`openspec/changes/<slug>/`, an ADR directory, a `docs/plans/` folder). If it has none, deliver the plan in the conversation — do not create a directory convention the project has not chosen.

The plan states:

- **Why** — the problem, tied to the request
- **What changes** — behavior deltas, not implementation detail
- **Design notes considered and deferred** — from step 4, each with its trigger
- **Tasks** — in **TDD order**: the failing test before the code that satisfies it
- **Risks** — what could break, what is hard to reverse

## 7. Present and STOP

```text
CONTEXT:      <repo topology, base branch and where it came from>
INSPECTED:    <files read, with citations>
FLOW:         <the real execution path>
DIAGNOSIS:    <named problems with evidence>
DEFERRED:     <patterns rejected by the gate, with triggers>
SKILLS LOADED:<from the routing table>
PLAN:         <TDD-ordered tasks>
OPEN QUESTIONS:
```

Then state the branch name you propose per repo, and the base each forks from, quoting where the base came from.

**This is a hard gate. Stop and wait for approval. Do not start `martin-work` on your own.**

## Optional: production context, read-only

Only when the design genuinely depends on real data shape or volume.

Credentials come from the project's `.env`. Never inline a connection string into a skill, a script, or a commit.

**`SELECT` only.** Never `INSERT`, `UPDATE`, `DELETE`, `ALTER`, `DROP`, `TRUNCATE`, `CREATE` or `GRANT` against a production host. Make it a guarantee rather than an intention by connecting through `PGOPTIONS='-c default_transaction_read_only=on'`, so a write fails at the server instead of relying on your discipline. Always `LIMIT` exploratory queries.

If a write would genuinely help, say so and let the user run it.
