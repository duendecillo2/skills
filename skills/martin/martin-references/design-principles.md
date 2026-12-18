# Design principles — minimalism gate

Shared by `martin-plan`, `martin-work` and `martin-verify`. Use only when a structural choice is live — an interface, abstraction, layer, wrapper, generic, base class, factory, strategy, event or configuration switch. Do not spend tokens restating textbook definitions; repo-specific conventions live in `CLAUDE.md` / `AGENTS.md` / ADRs and win over generic advice.

## Three-question gate (answer all three in writing)

1. **What existing code does this replace, or what duplication does it remove?** Cite `file:line` and a count. "Three call sites duplicate this validation: `a.ts:40`, `b.ts:112`, `c.ts:88`."
2. **What concrete failure breaks if I don't?** "A fourth caller is in the approved plan" is concrete. "We might need it later" is not.
3. **What does the reader pay?** One more indirection to follow, one more file to open, one more name to learn.

If (1) is empty, stop — write the line and record the idea with its trigger only if there is a real deferred decision. **Rule of three:** two occurrences are a coincidence; extract when the third pays for it. Prefer the project's existing helpers/types/fixtures (use the plan's reuse inventory), then the standard library or framework, then native features, and only then a new dependency.

## Fast diagnostic lens

Use these names only to describe a problem that already exists; they are not a target shape to build toward.

- Reasons to change conflict in one unit → split along the axis that actually changed.
- One new case edits the same `switch`/`if` chain in several places → wait for the third variant, then dispatch on type.
- A subtype rejects or narrows base behavior → composition, not a fatter base class.
- Implementors stub unsupported methods → split the interface by real client need.
- A concrete driver blocks a needed test seam → inject at the boundary; an interface with one implementation, no second planned and no used seam is ceremony.
- Orchestration sits inside an HTTP controller, React component or CLI handler → move rules inward; delivery parses, validates, delegates, formats.
- Look-alike mutable config that never varied → hardcode until it varies.

## Reject on sight

Speculative interface · indirection with one caller · config for a value that never varied · wrapper that only forwards · generic with one instantiation · event/hook with one subscriber added "for extensibility" · abstract base class before the second subclass · layer added to satisfy a diagram.

## Recording rejected patterns

Record only decisions a future reader could reopen, and always with a **verifiable trigger** ("extract a strategy once a third payment provider lands"). No trigger means it is a wish — say so instead of writing a doc.

- Local "when X, do Y" → one-line comment at the site: `// Deferred: <what> until <trigger>`, next to the duplicated code it justifies. Default for most deferrals.
- Architecture, data model, public contract or security boundary → ADR via `architecture-decision-records` (high-risk tier only).
- Plan → one `Deferred:` line per item. `martin-verify` persists the ones with a real trigger as an inline comment or ADR in the same change/PR; no trigger means it is dropped, not documented.
