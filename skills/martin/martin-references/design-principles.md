# Design principles — as a diagnostic lens

Shared by `martin-plan`, `martin-work`, `martin-verify` and `martin-pr`.

**You are not being asked to apply these principles. You are being asked to be able to name what is wrong, with evidence.**

SOLID, GRASP and Clean Code are vocabulary for describing a problem that already exists in the code. They are not a target shape to build toward. An abstraction introduced because a principle "says so" is speculation, and speculation is the most expensive kind of code: it costs the same to write as the real thing and pays back only if you guessed right.

## The gate

Before introducing any interface, abstraction, layer, wrapper, generic, base class, factory, strategy, event, or configuration switch, answer all three **in writing**:

1. **What exists today that this removes?** Name it with `file:line` and a count. "Three call sites duplicate this validation: `a.ts:40`, `b.ts:112`, `c.ts:88`."
2. **What breaks if I don't?** A concrete failure, not a feeling. "A fourth caller is in the approved plan" is concrete. "We might need it later" is not.
3. **What does the reader pay?** One more indirection to follow, one more file to open, one more name to learn.

If (1) is empty, stop — you are designing for a future you cannot see. Record the idea (see *Recording a rejected pattern*) and write the duplicated line.

**Rule of three.** Two occurrences are a coincidence; three are a pattern. Extracting at two is usually premature — the second occurrence rarely shows you the real axis of variation, so the abstraction you build at two is the wrong one often enough to not be worth it.

## Ponytail pressure — does this task need to exist at all?

The `ponytail` skill is the standard-library version of this gate. Load it whenever the three-question gate above is in play, especially during `martin-plan` and at every green point in `martin-work` and `martin-verify`. Its question, asked of the work as a whole, is: **does this code need to exist?**

- **Would not writing it be cheaper than writing it correctly?** A complex feature with no clear caller, a migration to a "cleaner" data shape nobody queried badly, an abstraction to satisfy a diagram — all of them have a default of "delete", and the burden of proof is on the author.
- **Is the implementation the smallest one that satisfies the tests?** Anything beyond "passes the test" is ship fuel. "Refactor after green" is a deferred cost paid with interest; "delete what I added speculatively while implementing" is paid now.
- **Standard library or platform first, custom code last.** A helper that re-implements what `Map`, `lodash`, `std::fs`, `path`, `Promise.all`, or the framework's own utility does is almost always a net loss even when it is shorter — because the second reader has to learn both the helper and what it shadows.
- **Native feature before new dependency.** A package that does one thing the runtime already does, badly or well, is not an asset. The cost is the install footprint, the supply-chain surface, the version pin in CI, the read-the-source-when-it-breaks tax.

The shortcut form: when in doubt, write the line. Refactor when the third occurrence pays for the abstraction. Do not introduce a configuration value that has never varied. Do not add an event with one subscriber "for extensibility". A wrapper that only forwards is a tax. A spec with one implementation is not dependency inversion, it is ceremony (see DIP caveat below).

## SOLID — smell, evidence, minimal fix

| | Smell that it is violated | Evidence to cite | Minimal fix | Do **not** |
|---|---|---|---|---|
| **SRP** | One unit changes for unrelated reasons; it shows up in every unrelated PR | Two commits touching the same file for different motives | Split along the axis of change that **actually happened** | Split along an axis you imagine |
| **OCP** | Adding a variant means editing the same `switch`/`if` chain in several places | Count the places one new case must touch | Once the **third** variant arrives, dispatch on type | Build the extension point at variant two |
| **LSP** | `instanceof` checks before use; an override that throws, or narrows what it accepts | The call site that has to ask what it is holding | Usually composition — the hierarchy was wrong | Add a base-class method that half the subtypes reject |
| **ISP** | Implementors stub methods with `throw new Error('not supported')` | The stubbed methods, per implementor | Split the interface along real client needs | Split an interface with one implementor |
| **DIP** | Business logic imports a concrete driver (`pg`, `axios`, `fs`) and cannot be tested without it | The test you cannot write | Inject the dependency at the boundary | Wrap a library you will never swap and can already fake |

**The DIP caveat is the one that matters most.** An interface with exactly one implementation, no second implementation planned, and no test that needs a seam is not dependency inversion — it is ceremony. The justification for DIP is a **seam you actually use**: a test double, a second adapter, a boundary you genuinely cross. Name the seam or skip the interface.

## GRASP — the subset that pays rent

- **Information Expert** — put the behavior where the data already lives. Smell: a service reaching into an entity's fields to compute something the entity could answer itself. This is the cheapest fix on this page and it removes coupling rather than adding indirection.
- **Low coupling / high cohesion** — the two worth measuring. Coupling: how many modules must change together. Cohesion: whether a module's exports serve one purpose or are a junk drawer. Both are observable in the diff; cite them rather than asserting them.
- **Controller** — orchestration belongs outside the delivery mechanism. Smell: business rules inside an HTTP controller, a React component, or a CLI handler. Fix: move the rule inward; the delivery layer parses, validates, delegates, and formats.
- **Pure Fabrication** and **Indirection** — the two most abused in this list. Both *add* a thing that does not model the domain. Justified only when they remove measured coupling. Apply the gate.
- **Protected Variations** — only where the variation has already happened, or is contractually certain (a documented API version, a regulated format). Anticipated variation is speculation wearing a principle's name.

## Clean Code — the parts that survive scrutiny

- **Names reveal intent.** The best refactor is usually a rename, and it costs nothing. If a name needs a comment to explain it, the name is wrong.
- **One thing, at one level of abstraction.** "Keep functions tiny" is contested and taken literally produces shredded call stacks. The honest test: can a reader hold it in their head, and does the name describe *everything* it does? A function whose name needs "and" is doing two things.
- **Comments say why, never what.** A comment restating the code is debt — it rots silently while the code moves on. Comment the constraint, the workaround, the surprising invariant.
- **Errors are part of the contract.** A swallowed error is a lie told to every caller. Pair with the `error-handling` skill and the `silent-failure-hunter` agent.
- **Boundaries.** Wrap a third-party library at the edge when you need to swap it or fake it in a test — not as a reflex.
- **Tests are the specification.** Keep them DAMP, not DRY: a test that requires tracing three helpers to understand has stopped documenting anything.

## Reject on sight

These are over-engineering with a principle cited as cover. Call them out in plan and in review:

- A speculative interface — one implementation, no seam in use
- Indirection with a single caller
- Configuration for a value that has never varied
- A wrapper that only forwards
- A generic/type parameter with one instantiation
- An event or hook with one subscriber, added "for extensibility"
- An abstract base class introduced before the second subclass exists
- A layer added to satisfy a diagram rather than to remove a dependency

The `ponytail`, `ponytail-review`, `code-simplification` and `karpathy-guidelines` skills exist for exactly this pressure. Route to them (see `../martin-references/skill-routing.md`) rather than relitigating it from memory.

**Notice the name `ponytail` is on the list twice.** The first one is the **principle** — the laziness gate, loaded during planning and at every green commit. The second one is the **review** — a one-line-per-finding pass over the diff, which belongs in `martin-verify` and `martin-pr`. Both matter, at different moments. Conflating them — "we already loaded ponytail" — skips the gate that is actually doing the work.

## Recording a rejected pattern

Analysis that fails the gate is still worth keeping — it is the argument the next person will otherwise have to rebuild from scratch. Do not build it; write it down:

- In `martin-plan`, under **Design notes considered and deferred**, with the trigger that would change the answer ("extract a strategy once a third payment provider lands")
- Or as an ADR, via the `architecture-decision-records` skill, when the decision shapes the codebase

A deferred pattern with a named trigger is a decision. A deferred pattern with no trigger is a wish.
