# Canon — one skill per concern

The catalogue is 444 skills, and many of them answer the same question. Three TDD skills, four debugging skills, two git workflows, two security checklists. That is not just a larger index: skills with overlapping descriptions **compete for the same trigger**, and the one that fires is a coin toss rather than the best one.

This file picks one per concern. The rest stay in the repo — nothing is deleted, and any profile can still name them — but the shipped profiles install only the canonical pick, and `martin` routes only to it.

`lib/validate.sh` enforces the table below: a canonical skill must exist and be installed by some layer; an alternate must exist (so "kept, not deleted" stays true); and no layer, profile or `martin` file may name an alternate. Change your mind by moving a name between columns, not by editing a profile around this file.

## Stack-agnostic — layer `core`

| Concern | Canonical | Alternates — kept, not installed | Why |
|---|---|---|---|
| Spec before code | `spec-driven-development` | | The only one that starts from a vague ask |
| Breaking a spec into tasks | `planning-and-task-breakdown` | `writing-plans`, `blueprint`, `plan-orchestrate` | `martin-plan` already produces the TDD-ordered list; this is the fallback for work outside martin, and the most direct of the four |
| The laziness gate | `ponytail`, `ponytail-review`, `ponytail-debt` | `code-simplification`, `lean-build`, `surgical-patch`, `safe-refactor` | `martin` calls ponytail by name at every green point. `code-simplification` applies the same pressure at 331 lines; the caveman ones are 16-line stubs |
| LLM behavioural guardrails | `karpathy-guidelines` | | 67 lines, cheap, no overlap |
| Incremental delivery | `incremental-implementation` | | |
| Test-driven development | `test-driven-development` | `tdd-workflow`, `tdd` | Discovers the repo's real test commands before the first RED; test pyramid, sizing model, mocking hierarchy. `tdd-workflow` is longer and assumes Jest; `tdd` is 38 lines |
| Debugging | `systematic-debugging` | `debugging-and-error-recovery`, `diagnosing-bugs`, `investigate-first` | Triggers *before* a fix is proposed, which is exactly when debugging goes wrong |
| Claiming something works | `verification-before-completion` | `verification-loop`, `verify-and-stop` | "Evidence before assertions". `verification-loop`'s description is too vague to trigger reliably |
| Code review | `code-review-and-quality` | `requesting-code-review`, `caveman-review` | Multi-axis; the others are thinner passes over the same ground |
| Receiving review | `receiving-code-review` | | A different concern: pushing back on wrong feedback instead of performing agreement |
| Git, commits, releases | `git-workflow-and-versioning` | `git-workflow` | Covers versioning and changelogs too, at half the length |
| Security | `security-and-hardening` | `security-review` | Threat model first, full OWASP including SSRF, uploads, supply chain, privacy, and LLM features. `security-review` spends a section on Solana |
| REST API design | `api-design` | `api-and-interface-design` | Concrete: status codes, pagination, filtering, versioning, rate limits |
| Frontend/backend contract | `contract-first` | | |
| Error handling | `error-handling` | | Covers TypeScript and Python |
| Recording decisions | `architecture-decision-records` | `documentation-and-adrs`, `domain-modeling` | `martin-verify` records trigger-bearing decisions in the same PR; one convention, not three |
| Module design | `codebase-design` | `hexagonal-architecture` | Deep-module vocabulary fits martin's YAGNI gate. Hexagonal is a full architecture to adopt, not a lens |
| Unfamiliar repo | `codebase-onboarding` | | |
| House style | `coding-standards` | | |
| CI | `ci-cd-and-automation` | | Solo, CI is the reviewer you don't have |
| Release and rollout | `shipping-and-launch` | `deployment-patterns` | Staged rollout, rollback plan, launch checklist |
| Production readiness audit | `production-audit` | | Local-evidence pre-launch and post-merge audit: auth, data, payments/webhooks, operations, rollback, launch-critical UX. No external audit service |
| Containers | `docker-patterns` | | |
| Observability | `observability-and-instrumentation` | | |
| Post-deploy check | `canary-watch` | | Outside the model workflow: CI/canary after deploy; merge alone is not production proof |
| Performance | `performance-optimization` | | Frontend, backend and queries in one |
| Project memory | `ck` | `continuous-learning-v2`, `growth-log`, `knowledge-ops` | Per-project, deterministic scripts. Four memory systems would each keep a partial record |
| Finding what the catalogue lacks | `find-skills` | | |

The `martin` skills themselves are in `core` too.

## Frontend, React always — layer `web-react`

| Concern | Canonical | Alternates — kept, not installed | Why |
|---|---|---|---|
| React | `react-patterns` | `frontend-patterns`, `frontend-ui-engineering` | React 18/19: server/client boundaries, Suspense, form actions. `frontend-patterns` is broader and older |
| Next.js | `nextjs-turbopack` | | |
| React performance | `react-performance` | | |
| React tests | `react-testing` | | |
| Browser-level flows | `e2e-testing` | | |
| Runtime evidence | `browser-testing-with-devtools` | | |
| Accessibility | `frontend-a11y` | `accessibility` | Web-specific; `accessibility` spans native platforms too |
| Visual direction for new UI | `frontend-design` | `taste-skill`, `soft-skill`, `minimalist-skill`, `brutalist-skill`, `gpt-tasteskill`, `stitch-skill`, `redesign-skill` | Official Anthropic, 1.27M installs on skills.sh (Dec 2026): forces a point of view before code. The alternates are single-look packs or older variants |
| UI/UX systems, style search and audit | `ui-ux-pro-max` | `design` | Searchable 79 styles, 192 palettes, 74 font pairings, 119 UX rules and stack guidance. `design` overlaps but lacks the searchable data |
| Interaction craft, motion and animation | `emil-design-eng`, `animate`, `review-animations`, `animation-performance` | `motion-foundations`, `motion-patterns`, `motion-advanced`, `motion-ui`, `frontend-design-direction` | Emil Kowalski's MIT set: 548k installs for `emil-design-eng`, 392k for `review-animations`, 161k for `animation-performance`. They separate animation decisions, construction, review and frame-budget diagnosis; the ECC motion skills are broader and overlap each other |
| shadcn/ui component implementation | `shadcn` | `ui-styling` | Official shadcn/ui skill, 271k installs, MIT. Matches the project's Radix + Tailwind stack with enforced composition rules; `ui-styling` is a thinner third-party summary |
| UI edge-case resilience | `break-ui` | | Feeds worst-case data (long labels, zero items, huge counts, non-Latin text) into a UI and fixes what breaks. Nothing else covers this |

## Data — layer `data`

| Concern | Canonical | Alternates — kept, not installed | Why |
|---|---|---|---|
| PostgreSQL | `supabase-postgres-best-practices` | `postgres-patterns` | Official Supabase skill, 525k installs, 32 focused rule files across queries, connections, security/RLS, schema, locking, data access and monitoring. `postgres-patterns` is a 3.8KB summary of the same material |
| Migrations | `database-migrations` | | Covers Prisma, TypeORM and Django |
| Redis | `redis-patterns` | | |

## TypeScript backend — layer `ts-backend`

| Concern | Canonical | Alternates — kept, not installed | Why |
|---|---|---|---|
| NestJS | `nestjs-patterns` | | |
| Node and Next.js route handlers | `backend-patterns` | | |
| Node.js service runtime and middleware | `nodejs-backend-patterns` | | Express/Fastify middleware, error handlers, pooling, auth and caching patterns from wshobson/agents (MIT) |
| TypeScript type modeling | `typescript-advanced-types` | | Generics, conditional/mapped types, type-safe API clients and event emitters from wshobson/agents (MIT) |
| Authentication and authorization implementation | `auth-implementation-patterns` | | JWT, refresh rotation, sessions, OAuth2, RBAC, ownership checks and password/rate-limit practices from wshobson/agents (MIT). Pairs with `security-and-hardening` |
| Prisma | `prisma-patterns` | | |

## Python backend — layer `py-backend`

| Concern | Canonical | Alternates — kept, not installed | Why |
|---|---|---|---|
| Python | `python-patterns` | | |
| Python tests | `python-testing` | | Plain pytest — what Flask projects use |
| Django | `django-patterns` | | |
| Django tests | `django-tdd` | | pytest-django and factory_boy |
| Django security | `django-security` | | Settings-level concerns the generic checklist does not know |
| Background jobs | `django-celery` | | |
| Flask | `flask` | | Vendored from `ar4mirez/samuel` for this: Flask 3, validation at the boundary, security and testing guardrails. Five candidates audited; two used the legacy `Model.query` API, one fired on any mention of Python, one was a 26-line stub |
| Django verification | | `django-verification` | Answers "verify" and competes with `martin-verify`, which already runs the project's real gates |

## Documents — layer `docs`

| Concern | Canonical | Alternates — kept, not installed | Why |
|---|---|---|---|
| Co-writing a document | `doc-coauthoring` | | |
| Word, PDF, slides, spreadsheets | `docx`, `pdf`, `pptx`, `xlsx` | | Triggers are file-type specific, so they cost almost nothing in trigger competition |

## Out of scope for these profiles

Not alternates — different stacks, installed by the full catalogue or by a profile that asks for them: `fastapi-patterns`, the Go, Rust, Java, Kotlin, Swift, Vue, Laravel and .NET skills, and the long tail of domain skills in `ecc` (healthcare, logistics, trading, networking).

## Known gaps

- None of the Flask candidates uses the SQLAlchemy 2.0 query style (`select()`, `Mapped[...]`). The vendored one avoids the legacy API rather than teaching the new one.
- Everything in `data` assumes PostgreSQL.
