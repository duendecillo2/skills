# Skills research — December 2026

Research behind the current `ts-web` / `py-web` profile curation. Sources checked on 2026-12-18:

- **[skills.sh](https://skills.sh/) leaderboard** (install counts and weekly trend)
- **GitHub API** for stars, trees and license metadata
- **Official/community skill packs**: `anthropics/skills`, `obra/superpowers`, `mattpocock/skills`, `nextlevelbuilder/ui-ux-pro-max-skill`, `anthropics/skills`, `supabase/agent-skills`, `shadcn-ui/ui`, `emilkowalski/skills`, `wshobson/agents`, `vercel-labs/agent-skills`, `Nutlope/hallmark`, `pbakaus/impeccable`, `microsoft/playwright-cli`, `better-auth/skills`, `stripe/ai`, `prisma/skills`

## What people actually use

Top relevant skills by `skills.sh` installs at the snapshot (rounded):

| Area | Skill | Installs | Source | License |
|---|---|---:|---|---|
| Design / frontend | `frontend-design` | 1.27M | anthropics/skills | no license upstream (already vendored) |
| Design / frontend | `design-taste-frontend` (`taste-skill`) | 916k | leonxlnx/taste-skill | MIT (already vendored) |
| React performance | `vercel-react-best-practices` | 1.0M | vercel-labs/agent-skills | adapted already as `react-performance` |
| UI quality review | `web-design-guidelines` | 999k | vercel-labs/agent-skills | no license file; not vendored |
| Design systems | `ui-ux-pro-max` | 522k | nextlevelbuilder | MIT (already vendored) |
| Design vocabulary / audit | `impeccable` | 498k | pbakaus/impeccable | Apache-2.0; very large plugin, overlaps existing lead design skills |
| Design engineering | `emil-design-eng` | 548k | emilkowalski/skills | MIT |
| Motion review | `review-animations` | 392k | emilkowalski/skills | MIT |
| Animation performance | `animation-performance` | 161k | emilkowalski/skills | MIT |
| Anti-slop pages | `hallmark` | 165k | Nutlope/hallmark | MIT; 7.1MB assets, overlaps design skills |
| PostgreSQL | `supabase-postgres-best-practices` | 525k | supabase/agent-skills | MIT |
| shadcn/ui | `shadcn` | 271k | shadcn-ui/ui | MIT |
| Browser automation | `playwright-cli` | 248k | microsoft/playwright-cli | existing e2e stack covers the need |
| Auth | `better-auth-best-practices` | 138k | better-auth/skills | no license detected; not vendored |
| Payments | `stripe-best-practices` | 109k | stripe/ai | not in current app scope |
| Core workflow | `superpowers` / `grill-me` / `code-review` / `tdd` | 300k–1.7M | obra, mattpocock | already vendored (observer/planning/testing/review layers) |

GitHub popularity agrees on the same shape: `affaan-m/ECC` (~325k stars) is the broad pattern catalog already vendored; `obra/superpowers` (~340k) and `mattpocock/skills` (~) supply the workflow layer; the missing high-signal pieces are **official stack skills** (Supabase, shadcn, auth/types) and **design-engineering craft** (Emil Kowalski).

## Gap analysis against this repo

Already strong and kept:

- workflow: `martin-*`, `ponytail`, `superpowers`, `addyosmani` lifecycle, `karpathy-guidelines`
- React/Next: `react-patterns`, `nextjs-turbopack`, `react-performance`, `react-testing`, `e2e-testing`, `browser-testing-with-devtools`, `frontend-a11y`
- design: `ui-ux-pro-max`, `frontend-design`, `taste` alternates
- backend: `nestjs-patterns`, `backend-patterns`, `api-design`, `contract-first`, `error-handling`, `security-and-hardening`, `observability-and-instrumentation`, `docker-patterns`, `ci-cd-and-automation`, `shipping-and-launch`, `database-migrations`, `redis-patterns`, `prisma-patterns`

Missing high-signal pieces added:

| Added | Why | Replaces / relation |
|---|---|---|
| `supabase-postgres-best-practices` | Official Supabase MIT skill, 32 focused rule files (queries, indexes, RLS, locks, pooling, schema, monitoring) vs a 3.8KB summary | canonical for PostgreSQL; `postgres-patterns` kept as alternate |
| `shadcn` | Official shadcn/ui MIT skill; enforces composition, forms, fields, icons, tokens, registries for the actual Radix + Tailwind stack | canonical for shadcn/ui; `ui-styling` kept as alternate |
| `emil-design-eng`, `animate`, `review-animations`, `animation-performance`, `break-ui` | Top-installed design-engineering and motion craft set: decisions, construction, review, frame budget, worst-case UI data | replaces broad/duplicative ECC motion skills in the profile; ECC motion skills stay as alternates |
| `auth-implementation-patterns` | JWT, refresh rotation, sessions, OAuth2, RBAC, ownership checks, password/rate limits | pairs with `security-and-hardening`; no existing auth-specific skill |
| `typescript-advanced-types` | Generics, conditional/mapped types, type-safe API clients and event emitters | fills the TypeScript type-modeling gap |
| `nodejs-backend-patterns` | Node/Express/Fastify middleware, error handlers, pooling, caching, auth patterns | complements `nestjs-patterns` / `backend-patterns` at runtime level |
| `production-audit` (already in repo) | local-evidence pre-launch/post-merge readiness audit: auth, data, payments/webhooks, operations, rollback, launch-critical UX | added to `core` |

## Explicitly not added

- **`web-design-guidelines`** (Vercel): high installs, but the upstream repo has no license file. Not copied; `frontend-a11y` + `ui-ux-pro-max` cover the audit surface.
- **`hallmark`**: excellent MIT skill, but 7.1MB of theme images and overlaps `frontend-design`/`ui-ux-pro-max` trigger space. Kept as research reference, not vendored.
- **`impeccable`**: 498k installs and Apache-2.0, but a 2.3MB plugin with its own command surface that duplicates the lead design role. Adding it would recreate trigger competition; not vendored.
- **`better-auth-best-practices`**: no license metadata; skipped.
- **`stripe-best-practices`**: only relevant if payments are in scope; skipped for a general web profile.
- **`playwright-cli` / `playwright-best-practices`**: existing `e2e-testing`, `browser-testing-with-devtools` and Anthropic `webapp-testing` already cover browser verification.
- **Vercel composition/view-transition skills**: not vendored (`vercel-labs/agent-skills` repo lacks a top-level license file); React composition is already covered by `react-patterns` + `shadcn`.

## Redundancy rules applied

- One canonical skill per concern in `profiles/CANON.md` (66 canonical picks over 45 alternates).
- The `ts-web` profile now installs 67 skills (plus two shared reference dirs) with ~5.8k description tokens vs ~28.2k for all 445 skills (~80% reduction in skill-index context).
- Removed from the active profile: duplicate design/generic alternates (`taste-skill` variants, `ui-styling`, ECC motion duplicates, `postgres-patterns` summary), irrelevant stack skills and long-tail domain skills. They remain in the repo and can be re-enabled with a custom profile.
- `martin-references/skill-routing.md` now routes explicitly to the new canonical skills.
