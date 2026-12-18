#!/usr/bin/env bash
# Verification gate driver for single- or multi-repo workspaces.
# Source of truth for every command it runs is .claude/repos.json.
#
#   ./.claude/verify.sh                      verify every repo that looks worked-on
#   ./.claude/verify.sh api-service         verify specific repos
#   ./.claude/verify.sh --coverage <repo>   also run the coverage command
#   ./.claude/verify.sh --list              show the registry
#
# Full output goes to /tmp/martin-verify/<repo>-<sha>.log; stdout stays compact.
# Exits non-zero on failure, a missing gate, or a gate that mutates the tree.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REG="$ROOT/.claude/repos.json"
LOG_DIR="${TMPDIR:-/tmp}/martin-verify"

[ -f "$REG" ] || { echo "FATAL: registry not found at $REG" >&2; exit 2; }
command -v python3 >/dev/null || { echo "FATAL: python3 required to read the registry" >&2; exit 2; }

bold=$'\033[1m'; red=$'\033[31m'; grn=$'\033[32m'; yel=$'\033[33m'; dim=$'\033[2m'; off=$'\033[0m'

# reg <repo> <key> [subkey] -> value, or empty string for null/missing
reg() {
  python3 - "$REG" "$@" <<'PY'
import json, sys
reg = json.load(open(sys.argv[1]))
node = reg.get(sys.argv[2])
if node is None:
    sys.exit(3)
for k in sys.argv[3:]:
    node = (node or {}).get(k)
print("" if node is None else node)
PY
}

repo_names() {
  python3 -c "import json,sys;print('\n'.join(k for k in json.load(open(sys.argv[1])) if not k.startswith('_')))" "$REG"
}

# A single-repo registry sits inside the repo itself; a multi-repo registry
# sits in a workspace whose child dirs are the repos.
repo_dir() {
  local r="$1"
  if [ -d "$ROOT/$r" ]; then printf '%s\n' "$ROOT/$r"
  elif [ "$(repo_names | wc -l)" -eq 1 ] && [ -e "$ROOT/.git" ]; then printf '%s\n' "$ROOT"
  else printf '%s\n' "$ROOT/$r"; fi
}

if [ "${1:-}" = "--list" ]; then
  printf "%-26s %-42s %-14s %s\n" REPO SLUG BASE STACK
  while read -r r; do
    printf "%-26s %-42s %-14s %s\n" "$r" "$(reg "$r" slug)" "$(reg "$r" base)" "$(reg "$r" stack)"
  done < <(repo_names)
  exit 0
fi

WITH_COVERAGE=0
TARGETS=()
for arg in "$@"; do
  case "$arg" in
    --coverage) WITH_COVERAGE=1 ;;
    -*) echo "unknown flag: $arg" >&2; exit 2 ;;
    *) TARGETS+=("${arg%/}") ;;
  esac
done

# No explicit targets: pick repos that are off their base branch or have local edits.
if [ ${#TARGETS[@]} -eq 0 ]; then
  while read -r r; do
    rr="$(repo_dir "$r")"
    [ -e "$rr/.git" ] || continue
    branch="$(git -C "$rr" rev-parse --abbrev-ref HEAD 2>/dev/null)"
    base="$(reg "$r" base)"
    dirty="$(git -C "$rr" status --porcelain 2>/dev/null | head -1)"
    if [ "$branch" != "$base" ] || [ -n "$dirty" ]; then TARGETS+=("$r"); fi
  done < <(repo_names)
  if [ ${#TARGETS[@]} -eq 0 ]; then echo "Nothing to verify: every repo is on its base branch and clean."; exit 0; fi
  echo "${dim}Auto-selected worked-on repos: ${TARGETS[*]}${off}"
  echo
fi

mkdir -p "$LOG_DIR"
FAILED=()
SKIPPED=()
NOGATES=()

for r in "${TARGETS[@]}"; do
  if ! reg "$r" slug >/dev/null 2>&1; then
    echo "${red}FATAL${off}: '$r' is not in the registry. Run --list to see valid names." >&2
    exit 2
  fi
  dir="$(repo_dir "$r")"
  [ -d "$dir" ] || { echo "${red}FATAL${off}: $dir does not exist" >&2; exit 2; }

  slug="$(reg "$r" slug)"
  branch="$(git -C "$dir" rev-parse --abbrev-ref HEAD 2>/dev/null || echo '?')"
  sha="$(git -C "$dir" rev-parse --short=12 HEAD 2>/dev/null || echo 'nohash')"
  base="$(reg "$r" base)"
  echo "${bold}=== $r${off} ${dim}($slug | '$branch' | base '$base' | $sha)${off}"

  if [ -n "$(git -C "$dir" status --porcelain 2>/dev/null)" ]; then
    echo "  ${red}FAIL${off} tree  ${dim}working tree is dirty before verify; commit or clean it first${off}"
    FAILED+=("$r:dirty-before")
    echo
    continue
  fi

  log="$LOG_DIR/${r//\//_}-${sha}.log"
  : >"$log"
  gates=(build test lint)
  [ "$WITH_COVERAGE" -eq 1 ] && gates+=(coverage)
  ran=0

  for g in "${gates[@]}"; do
    if [ "$g" = "coverage" ]; then cmd="$(reg "$r" coverage)"; else cmd="$(reg "$r" verify "$g")"; fi
    if [ -z "$cmd" ]; then
      echo "  ${yel}SKIP${off} $g  ${dim}(no $g gate in this repo)${off}"
      SKIPPED+=("$r:$g")
      continue
    fi
    echo "  ${dim}RUN  $g  -> $cmd${off}"
    ran=$((ran + 1))
    if ( cd "$dir" && eval "$cmd" ) >>"$log" 2>&1; then
      echo "  ${grn}PASS${off} $g"
    else
      echo "  ${red}FAIL${off} $g  ${dim}(log: $log)${off}"
      echo "${dim}--- last 15 lines ---${off}"
      tail -n 15 "$log" | sed 's/^/    /'
      FAILED+=("$r:$g")
      break   # fail fast within a repo; later gates are meaningless
    fi
  done

  if [ "$ran" -eq 0 ]; then
    echo "  ${red}NO GATES RAN${off} - this repo verifies nothing automatically."
    NOGATES+=("$r")
  fi

  if [ -n "$(git -C "$dir" status --porcelain 2>/dev/null)" ]; then
    echo "  ${red}TREE MUTATED${off} - a gate changed tracked files:"
    git -C "$dir" status --short | head -n 12 | sed 's/^/    /'
    FAILED+=("$r:tree-mutated")
  fi
  echo "  ${dim}log: $log${off}"
  echo
done

echo "${bold}--- summary ---${off}"
[ ${#SKIPPED[@]} -gt 0 ] && echo "${yel}skipped:${off} ${SKIPPED[*]}"
if [ ${#FAILED[@]} -gt 0 ]; then
  echo "${red}FAILED:${off} ${FAILED[*]}"
  exit 1
fi
if [ ${#NOGATES[@]} -gt 0 ]; then
  echo "${red}UNVERIFIED:${off} ${NOGATES[*]} - no automated gate exists; these need manual verification."
  exit 1
fi
echo "${grn}All gates passed${off} for: ${TARGETS[*]}"
