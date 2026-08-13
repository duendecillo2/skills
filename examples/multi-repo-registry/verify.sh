#!/usr/bin/env bash
# Verification gate driver for a multi-repo workspace.
# Source of truth for every command it runs is .claude/repos.json.
#
#   ./.claude/verify.sh                      verify every repo that looks worked-on
#   ./.claude/verify.sh api-service       verify specific repos    
#   ./.claude/verify.sh --coverage <repo>    also run the coverage command
#   ./.claude/verify.sh --list               show the registry
#
# Exits non-zero if any gate fails. Skipped gates are reported, never silent.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REG="$ROOT/.claude/repos.json"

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
    [ -d "$ROOT/$r/.git" ] || continue
    branch="$(git -C "$ROOT/$r" rev-parse --abbrev-ref HEAD 2>/dev/null)"
    base="$(reg "$r" base)"
    dirty="$(git -C "$ROOT/$r" status --porcelain 2>/dev/null | head -1)"
    if [ "$branch" != "$base" ] || [ -n "$dirty" ]; then TARGETS+=("$r"); fi
  done < <(repo_names)
  if [ ${#TARGETS[@]} -eq 0 ]; then echo "Nothing to verify: every repo is on its base branch and clean."; exit 0; fi
  echo "${dim}Auto-selected worked-on repos: ${TARGETS[*]}${off}"
  echo
fi

FAILED=()
SKIPPED=()
NOGATES=()

for r in "${TARGETS[@]}"; do
  if ! reg "$r" slug >/dev/null 2>&1; then
    echo "${red}FATAL${off}: '$r' is not in the registry. Run --list to see valid names." >&2
    exit 2
  fi
  dir="$ROOT/$r"
  [ -d "$dir" ] || { echo "${red}FATAL${off}: $dir does not exist" >&2; exit 2; }

  branch="$(git -C "$dir" rev-parse --abbrev-ref HEAD 2>/dev/null || echo '?')"
  base="$(reg "$r" base)"
  echo "${bold}=== $r${off} ${dim}($(reg "$r" slug) | on '$branch' | base '$base')${off}"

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
    if ( cd "$dir" && eval "$cmd" ) >/tmp/verify-$$.log 2>&1; then
      echo "  ${grn}PASS${off} $g"
    else
      echo "  ${red}FAIL${off} $g"
      echo "${dim}--- last 40 lines ---${off}"
      tail -40 /tmp/verify-$$.log | sed 's/^/    /'
      echo "${dim}--- full log: /tmp/verify-$$.log ---${off}"
      FAILED+=("$r:$g")
      break   # fail fast within a repo; later gates are meaningless
    fi
  done
  [ "$ran" -eq 0 ] && { echo "  ${red}NO GATES RAN${off} - this repo verifies nothing automatically."; NOGATES+=("$r"); }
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
