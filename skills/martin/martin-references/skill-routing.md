# Skill routing table

Shared by `martin-plan`, `martin-work`, `martin-verify` and `martin-pr`.

A checklist written in prose gets *partially* executed — the model runs what it remembers and quietly skips the rest. A table does not have that failure mode. **A routing hit is an instruction, not a suggestion: load the skill before writing the code, not after review flags it.**

Every name below was verified present in this repo, and is the canonical pick for its concern — `profiles/CANON.md` records what each was chosen over, and `lib/validate.sh` fails the build if this table ever names an alternate. If one is genuinely not installed in the current environment, say so in one line and continue — do not silently substitute your own recollection of what that skill would have said.

## How to read this

- **Signal** — what you observe in the issue, the plan, or the diff.
- **Load** — the skill to read before acting. Multiple entries means read them in order.
- **Stage** — where it earns its keep: P = plan, W = work, V = verify, R = pr.

## Always, regardless of stack

| Signal | Load | Stage |
|---|---|---|
| Starting from a vague ask, no written spec | `spec-driven-development` | P |
| A spec exists, needs breaking into tasks | `planning-and-task-breakdown` | P |
| The plan proposes any structure at all — a class, an interface, a layer, a flag, a config key | `ponytail` | P, every W green point |
| Work spans more than one file | `incremental-implementation` | W |
| Any behavior change at all | `test-driven-development` | W |
| About to claim something works | `verification-before-completion` | V |
| Before opening the PR | `ponytail-review` (one-line-per-finding pass over the diff), `code-review-and-quality` | R |
| Review feedback came back | `receiving-code-review` | R |
| Branching, commit messages, release/versioning | `git-workflow-and-versioning` | W, R |
| The diff grew layers | `ponytail-review`, `karpathy-guidelines` | V, R |
| A decision shapes the codebase | `architecture-decision-records` | P |
| Unfamiliar repo | `codebase-onboarding`, `codebase-design` | P |
| No house style is evident | `coding-standards` | W |

## By what the change touches

| Signal | Load | Stage |
|---|---|---|
| `.tsx` / `.jsx`, React components, hooks | `react-patterns` | W |
| Next.js app router, bundling, dev-server speed | `nextjs-turbopack` | W |
| React render cost, bundle size, waterfalls | `react-performance` | W, V |
| NestJS module / controller / provider / DTO | `nestjs-patterns`, `backend-patterns` | W |
| Django models, views, DRF serializers, settings | `django-patterns` | W |
| Django tests — pytest-django, factories | `django-tdd` | W, V |
| Django settings, auth, CSRF, deploy config | `django-security` | W |
| Background jobs, Celery tasks, beat schedules | `django-celery` | W |
| Flask app factory, blueprints, extensions | `flask` | W |
| Any other Python, including Flask tests | `python-patterns`, `python-testing` | W |
| A REST surface is added or changed | `api-design` | P, W |
| Frontend and backend must agree on a payload | `contract-first` | P |
| SQL, schema, indexes, query plans | `postgres-patterns` | W |
| Prisma schema or client calls | `prisma-patterns` | W |
| Any migration | `database-migrations` | P, W, V |
| Caching, rate limiting, locks, pub/sub | `redis-patterns` | W |
| Error paths, retries, failure surfaces | `error-handling` | W |
| Accessibility of a user-facing change | `frontend-a11y` | W, V |
| Visual/UX quality of a new surface | `ui-ux-pro-max` | W |
| Containers, compose, local service topology | `docker-patterns` | W |
| Pipelines, deploy, rollout, rollback | `ci-cd-and-automation`, `shipping-and-launch` | R |
| Logging, metrics, tracing, alerting | `observability-and-instrumentation` | W, V |
| Where a module boundary or a seam should go | `codebase-design` | P |
| Building an MCP server | `mcp-server-patterns` | W |
| Docs or ADRs as a deliverable | `doc-coauthoring` | R |

**Other stacks** — this table is not Next/Nest-only. Go: `golang-patterns`, `golang-testing`. FastAPI: `fastapi-patterns`. Rust: `rust-patterns`, `rust-testing`. Java: `springboot-patterns`, `java-coding-standards`. Vue: `vue-patterns`. Laravel: `laravel-patterns`. Kotlin: `kotlin-patterns`. Swift: `swiftui-patterns`.

## Testing and verification

| Signal | Load | Stage |
|---|---|---|
| Component/unit tests for React | `react-testing` | W, V |
| Browser-level user flow | `e2e-testing` | V |
| Needs real runtime evidence — DOM, console, network | `browser-testing-with-devtools` | V |
| A test fails and the cause is not obvious | `systematic-debugging` | W, V |
| Performance requirement or suspected regression | `performance-optimization` | V |

## Security — non-negotiable triggers

Load `security-and-hardening` — plus `django-security` in a Django project — whenever the change touches any of: authentication, authorization, session handling, user-supplied input reaching a query or a filesystem path, secrets or tokens, file upload, outbound requests to a URL the user controls, payment logic, or personal data.

This one is not a judgment call. If the diff touches the list, the skills get read.

## Agents — `martin-pr`

Subagents run the review in parallel over the diff. **They install only for Claude Code and OpenCode** (Codex and Copilot use incompatible agent formats). Where they are unavailable, fall back to the skills in the last column and say which path you took.

| Trigger in the diff | Agent | Fallback skill |
|---|---|---|
| Every change | `code-reviewer` | `code-review-and-quality` |
| `.ts` / `.js` | `typescript-reviewer` | `coding-standards` |
| React components | `react-reviewer` | `react-patterns` |
| `.vue` | `vue-reviewer` | `vue-patterns` |
| Django | `django-reviewer` | `django-patterns` |
| Python / Go / Rust / Java / PHP | `python-reviewer`, `go-reviewer`, `rust-reviewer`, `java-reviewer`, `php-reviewer` | the matching `*-patterns` skill |
| SQL, schema, migrations | `database-reviewer` | `postgres-patterns`, `database-migrations` |
| The security trigger list above | `security-reviewer` | `security-and-hardening` |
| New or changed behavior | `pr-test-analyzer` | `test-driven-development` |
| `catch` blocks, optional chaining over failures | `silent-failure-hunter` | `error-handling` |
| New public types or interfaces | `type-design-analyzer` | `api-design` |
| Hot path or measured regression | `performance-optimizer` | `performance-optimization` |
| The diff grew layers | `code-simplifier` | `ponytail-review` |

Others worth knowing, outside the review set: `architect` and `planner` (design exploration in stage 1), `code-explorer` (locating behavior in an unfamiliar repo), `build-error-resolver` (a red build with an opaque error), `e2e-runner` (driving the browser suite), `refactor-cleaner` (dead code after a change lands).

## When a signal fires but the skill would not help

Say so and move on. A routing table that gets followed ritually into irrelevant advice is worse than one that gets followed with judgment — but the judgment has to be **stated**, not silent. One line is enough: "skipped `redis-patterns`; the cache here is a request-scoped map, not Redis."
