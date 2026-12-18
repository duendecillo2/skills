# martin-ctl (Rust)

Deterministic helper for the `martin` workflow. Replaces the former Python helper with a dependency-free Rust binary built from this crate (`std` only).

## Build

```bash
./lib/build-martin-ctl.sh
# or
cargo build --release --locked --manifest-path tools/martin-ctl/Cargo.toml
```

Normal installs run `lib/build-martin-ctl.sh`, which copies the release binary to `skills/martin/martin-references/scripts/martin-ctl`. `./install.sh --dry-run` skips the build. On Linux without a C linker (`cc`), build the static musl target:

```bash
rustup target add x86_64-unknown-linux-musl
CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
  cargo build --release --locked --manifest-path tools/martin-ctl/Cargo.toml \
  --target x86_64-unknown-linux-musl
```

The compiled binary is gitignored; rebuild after pulling changes with `./lib/build-martin-ctl.sh` or `./install.sh --profile ts-web`.

## Tests

```bash
cargo test --manifest-path tools/martin-ctl/Cargo.toml
```

Unit tests cover JSON parsing, docs/sensitive path classification and state-key parsing. `./lib/validate.sh` runs `cargo check` for the crate.

## Commands

```text
martin-ctl context   [--root DIR] [--repo NAME]
martin-ctl state     [--root DIR] [--branch BRANCH]
martin-ctl route     [--root DIR] [--repo NAME] [--files FILE ... | --diff]
martin-ctl pre-work  --state FILE [--root DIR] [--no-fetch]
martin-ctl verify    --state FILE [--root DIR] [--repo NAME] [--coverage]
martin-ctl certify   --state FILE [--root DIR]
martin-ctl pre-pr    --state FILE [--root DIR] [--repo NAME] [--no-fetch]
```

- `context`/`state`/`route` are read-only deterministic helpers (state also ensures `.claude/runs/` is in `.git/info/exclude`).
- `pre-work` validates clean state, fetches the per-repo base and creates/checks out `target_branch`.
- `verify` runs registry gates (or `.claude/verify.sh` / `package.json` fallback), logs to `/tmp/martin-verify/<branch-slug>/<repo>/`, fails on tree mutation and writes `CODE_VERIFIED_AT`, `VERIFIED_AT` and `VERIFY`.
- `certify` advances `VERIFIED_AT` after docs-only commits, refusing any code/config/test change since `CODE_VERIFIED_AT`.
- `pre-pr` checks clean tree, certification match, docs-only gaps, tier coherence against the real diff, and base mergeability via `git merge-tree`.

See the root [`README.md`](../../README.md) for the workflow and `profiles/CANON.md` for skill selection.
