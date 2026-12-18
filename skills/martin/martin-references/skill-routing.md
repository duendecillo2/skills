# Skill routing — compact index

Shared by `martin-plan`, `martin-work` and `martin-verify`. Load a listed skill **before** writing the code, not after review flags it. If a routed skill is not installed, say so in one line and continue — never invent what it would have said.

## Deterministic path routing

For a diff, run the helper (relative to the installed skill directory: `../martin-references/scripts/martin-ctl.py route`; fall back to `python3` if not executable):

```bash
python3 ../martin-references/scripts/martin-ctl.py route --root <workspace>
```

It maps changed files and diff signals to skills and reviewers using glob rules — load those skills. In `martin-plan`, pass the intended files with `--files <path ...>`. It does not replace judgment; if a path is unknown, use the compact signals below.

| Signal | Load |
|---|---|
| Vague ask without a written spec | `spec-driven-development` |
| Spec needs breaking into tasks | `planning-and-task-breakdown` |
| Behavior change or bug fix | `test-driven-development` |
| Work spans several files or slices | `incremental-implementation` |
| Before planning structure, or adding an abstraction | `ponytail` (semantic gate; not a per-green-point ritual) |
| Before claiming completion | `verification-before-completion` |
| Diff-level simplification review | `ponytail-review` (in `martin-verify` only) |
| Review feedback received | `receiving-code-review` |
| Branching, commits, releases | `git-workflow-and-versioning` |
| Decision shapes architecture/data/contract | `architecture-decision-records` |
| Unfamiliar repo or unclear module boundary | `codebase-onboarding`, `codebase-design` |
| No evident house style | `coding-standards` |
| A test fails and root cause is unclear | `systematic-debugging` |
| Performance requirement or measured regression | `performance-optimization` |
| UI visual direction / design system / UX rules | `frontend-design`, `ui-ux-pro-max` |
| shadcn/ui components or Tailwind tokens | `shadcn` |
| Interaction polish, motion or animation | `emil-design-eng`, `animate` |
| Reviewing animation or frame drops | `review-animations`, `animation-performance` |
| Stress-testing UI with worst-case data | `break-ui` |
| Accessibility of user-facing change | `frontend-a11y` |
| React/Next behaviors and performance | `react-patterns`, `nextjs-turbopack`, `react-performance`, `react-testing` |
| NestJS / Node backend modules and runtime | `nestjs-patterns`, `backend-patterns`, `nodejs-backend-patterns`, `typescript-advanced-types` |
| Django / Flask / Python service | `django-patterns`, `django-tdd`, `django-security`, `django-celery`, `flask`, `python-patterns`, `python-testing` |
| REST contract or API payload change | `api-design`, `contract-first` |
| SQL, schema, indexes, RLS, query plans, locks | `supabase-postgres-best-practices` |
| Prisma schema or client calls | `prisma-patterns` |
| Any migration | `database-migrations` |
| Caching, rate limiting, locks, pub/sub | `redis-patterns` |
| Errors, retries, failure surfaces | `error-handling` |
| Containers or compose topology | `docker-patterns` |
| Deploy, rollout, rollback, observability | `ci-cd-and-automation`, `shipping-and-launch`, `observability-and-instrumentation`, `production-audit` |
| Browser flows or runtime evidence | `e2e-testing`, `browser-testing-with-devtools` |

Other stacks: Go `golang-patterns` / `golang-testing`; FastAPI `fastapi-patterns`; Rust `rust-patterns` / `rust-testing`; Java `springboot-patterns` / `java-coding-standards`; Vue `vue-patterns`; Laravel `laravel-patterns`; Kotlin `kotlin-patterns`; Swift `swiftui-patterns`.

## Security — non-negotiable triggers

Load `security-and-hardening`, plus `auth-implementation-patterns` when authentication, sessions or tokens are touched, and `django-security` in Django, whenever the diff touches: authentication, authorization, session handling, user input reaching a query/path, secrets or tokens, file upload, user-controlled outbound URLs, payment logic or personal data. Also load `production-audit` for pre-launch/post-merge readiness checks. This is not a judgment call.

## Reviewers

Review agents are conditional on **tier** and **triggers**, not a fixed fleet:

- `lite`: none unless a new risk trigger appears; if it does, report it and escalate.
- `standard`: one independent `code-reviewer` + just the specialists the diff triggers from the routing output (`security-reviewer`, `database-reviewer`, `<lang>-reviewer`, `pr-test-analyzer` only for new branching logic or ≥40 production lines, `silent-failure-hunter` for new swallowed failures).
- `high-risk`: `code-reviewer`, `security-reviewer`, the relevant language/framework/database reviewers, and `pr-test-analyzer`.

Agents install only for Claude Code and OpenCode. Codex/Copilot use the fallback skills: `code-review-and-quality`, `security-and-hardening`, `supabase-postgres-best-practices` + `database-migrations`, `<lang>-patterns` (`python-patterns`, `react-patterns`, `vue-patterns`, `django-patterns`, `golang-patterns`, `rust-patterns`, `java-coding-standards`), `test-driven-development`, `error-handling`, `api-design`, `performance-optimization`, `ponytail-review`. Say which path you took. Other useful agents: `code-explorer`, `build-error-resolver`, `refactor-cleaner`, `e2e-runner`, `architect`.

Pass reviewers only the plan/acceptance criteria, the `git diff -U5` and touched tests — never the previous conversation. Findings must be `SEVERITY | FILE:LINE | PROBLEM | WHY | FIX`.

## When a signal fires but the skill will not help

State it in one line and move on: "skipped `redis-patterns`; the cache here is a request-scoped map, not Redis." A routing table followed ritually is worse than one used with judgment that is stated.
