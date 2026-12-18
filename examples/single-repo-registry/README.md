# Single-repo registry

For a project that lives in one repo. The `martin-*` skills read it the same way they read a multi-repo one.

```bash
mkdir -p <project>/.claude
cp examples/single-repo-registry/repos.example.json  <project>/.claude/repos.json
cp examples/multi-repo-registry/verify.sh            <project>/.claude/verify.sh
# edit repos.json, then:
./.claude/verify.sh --list
./.claude/verify.sh
```

The driver is the same file as the multi-repo one — it handles a single-repo registry (registry at the repo root) and a multi-repo workspace, keeps full logs under `/tmp/martin-verify/`, prints compact PASS/FAIL/SKIP, and fails if a gate mutates the tree. For automated certification from the workflow, `martin-ctl.py verify --state <state>` runs the same registry commands and writes `CODE_VERIFIED_AT`/`VERIFIED_AT`/`VERIFY`; `martin-ctl.py certify` accepts later docs-only commits and `pre-pr` checks mergeability and tier coherence.

## Why bother with one repo

The registry is not multi-repo bookkeeping. Its job is to make the gate commands **data** instead of something the agent reconstructs from memory each session, and that argument gets *stronger* when you work alone:

- Nobody else notices that lint quietly never ran.
- The traps are per-project and easy to forget — that `test` must be `vitest run` and not bare `vitest`, that the `lint` script has `--fix` baked in and mutates the tree it is judging.
- A gate that genuinely does not exist is recorded as a deliberate `SKIP`. "Nothing ran" never gets reported as "everything passed".

Without it, `martin-ctl.py verify` falls back to `.claude/verify.sh` or `package.json` scripts — which works for a quick check, but re-derives the same answer every session and silently misses the traps you already paid to learn.
