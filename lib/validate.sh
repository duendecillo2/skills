#!/usr/bin/env bash
# Validate the repo. Run it locally, from the pre-commit hook, or in CI - it is
# the same script in all three, so a green hook means a green pipeline.
#
#   ./lib/validate.sh          all checks
#   ./lib/validate.sh --quiet  only failures
#
# What it protects, all of which has actually broken here before:
#   - a skill whose frontmatter a tool would reject at load time
#   - two collections claiming one name in the flat namespace tools install into
#   - a routing table pointing at a skill or agent that does not exist
#   - a shared reference file that stops resolving once installed

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export LC_ALL=C
if ! command -v cargo >/dev/null 2>&1 && [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

red=$'\033[31m'; grn=$'\033[32m'; yel=$'\033[33m'; dim=$'\033[2m'; bold=$'\033[1m'; off=$'\033[0m'
QUIET=0; [ "${1:-}" = "--quiet" ] && QUIET=1
failures=0

pass() { [ "$QUIET" -eq 1 ] || echo "  ${grn}ok${off}   $1"; }
fail() { echo "  ${red}FAIL${off} $1"; failures=$((failures + 1)); }
skip() { [ "$QUIET" -eq 1 ] || echo "  ${yel}skip${off} $1"; }
head_() { [ "$QUIET" -eq 1 ] || echo "${bold}$1${off}"; }

# --- shell and python syntax -------------------------------------------------
head_ "syntax"
if bash -n install.sh 2>/dev/null; then pass "install.sh parses"; else fail "install.sh has a syntax error"; fi
if bash -n lib/validate.sh 2>/dev/null; then pass "lib/validate.sh parses"; else fail "lib/validate.sh has a syntax error"; fi
if bash -n examples/multi-repo-registry/verify.sh 2>/dev/null; then pass "verify.sh template parses"; else fail "verify.sh template has a syntax error"; fi
if bash -n lib/build-martin-ctl.sh 2>/dev/null; then pass "lib/build-martin-ctl.sh parses"; else fail "lib/build-martin-ctl.sh has a syntax error"; fi
if command -v python3 >/dev/null 2>&1; then
  if python3 -m py_compile lib/to-opencode-agent.py 2>/dev/null; then
    pass "lib/to-opencode-agent.py compiles"
  else
    fail "lib/to-opencode-agent.py does not compile"
  fi
  rm -rf lib/__pycache__
else
  skip "python3 not installed - converter not checked"
fi
if command -v cargo >/dev/null 2>&1; then
  if cargo check --quiet --manifest-path tools/martin-ctl/Cargo.toml 2>/dev/null; then
    pass "tools/martin-ctl (Rust) compiles"
  else
    fail "tools/martin-ctl (Rust) does not compile"
  fi
else
  skip "cargo not installed - martin-ctl not checked"
fi

# --- frontmatter -------------------------------------------------------------
# A tool reads name and description to decide whether to load a skill at all.
# Missing either makes the skill dead weight that still costs index space.
head_ "frontmatter"
bad_fm=0
while IFS= read -r f; do
  if ! head -1 "$f" | grep -q '^---$'; then
    fail "no frontmatter: $f"; bad_fm=1; continue
  fi
  fm="$(awk 'NR>1 && /^---$/{exit} NR>1' "$f")"
  grep -q '^name:'        <<<"$fm" || { fail "no name: $f"; bad_fm=1; }
  grep -q '^description:' <<<"$fm" || { fail "no description: $f"; bad_fm=1; }
done < <(find skills -name SKILL.md; find agents -name '*.md' 2>/dev/null)
[ "$bad_fm" -eq 0 ] && pass "every SKILL.md and agent declares name + description"

# --- OpenCode slash commands --------------------------------------------------
# OpenCode does not expose skills as slash commands on its own; commands/<coll>/
# <skill>.md becomes ~/.config/opencode/commands/<skill>.md. A command pointing
# at a skill that does not exist is a slash command that silently does nothing.
head_ "commands"
bad_cmd=0
for f in commands/*/*.md; do
  [ -f "$f" ] || continue
  if ! head -1 "$f" | grep -q '^---$'; then
    fail "command has no frontmatter: $f"; bad_cmd=1; continue
  fi
  fm="$(awk 'NR>1 && /^---$/{exit} NR>1' "$f")"
  grep -q '^description:' <<<"$fm" || { fail "command has no description: $f"; bad_cmd=1; }
  name="$(basename "$f" .md)"
  [ -n "$(find skills -mindepth 2 -maxdepth 3 -type d -name "$name" -exec test -f '{}/SKILL.md' ';' -print -quit)" ] \
    || { fail "command $f names a skill that does not exist: $name"; bad_cmd=1; }
done
[ "$bad_cmd" -eq 0 ] && pass "every OpenCode command points at an existing skill and declares description"

# --- flat-namespace collisions -----------------------------------------------
# Every tool installs skills flat, by folder name. Two collections shipping one
# name means whichever installs last silently wins and the other is unreachable.
head_ "namespace"
dupes="$(find skills -mindepth 2 -maxdepth 3 -type d -exec test -f '{}/SKILL.md' ';' -print \
          | xargs -n1 basename | sort | uniq -d)"
if [ -z "$dupes" ]; then
  pass "no duplicate skill names across collections"
else
  while IFS= read -r d; do
    fail "name claimed by more than one collection: $d"
    [ "$QUIET" -eq 1 ] || find skills -mindepth 2 -maxdepth 3 -type d -name "$d" | sed 's/^/         /'
  done <<<"$dupes"
fi

# --- routing table points at things that exist -------------------------------
# The whole argument for a routing table is that it either works or fails loudly.
# A row naming a skill that was never vendored fails quietly, which is worse
# than having no table at all.
head_ "routing"
ROUTING="skills/martin/martin-references/skill-routing.md"
if [ ! -f "$ROUTING" ]; then
  skip "no routing table at $ROUTING"
else
  known="$( { find skills -mindepth 2 -maxdepth 3 -type d -exec test -f '{}/SKILL.md' ';' -print \
                | xargs -n1 basename
              find agents -name '*.md' 2>/dev/null | xargs -n1 basename | sed 's/\.md$//'
            } | sort -u )"
  # Table rows only, and only the columns that name skills - the first column
  # describes the signal and legitimately contains code (`catch`, `.tsx`).
  # Backticked identifiers only, so globs like *-patterns and prose like
  # `file:line` are skipped rather than reported as missing.
  referenced="$(grep '^|' "$ROUTING" \
                 | awk -F'|' '{for (i = 3; i <= NF; i++) printf "%s ", $i; print ""}' \
                 | grep -oE '`[a-z][a-z0-9-]+`' | tr -d '`' | sort -u)"
  missing=""
  while IFS= read -r name; do
    [ -z "$name" ] && continue
    grep -qxF "$name" <<<"$known" || missing="$missing $name"
  done <<<"$referenced"
  if [ -z "$missing" ]; then
    pass "every skill/agent named in the routing table exists ($(wc -l <<<"$referenced") referenced)"
  else
    for m in $missing; do fail "routing table names something that does not exist: $m"; done
  fi
fi

# --- profiles name things that exist -----------------------------------------
# A profile is a curated index for one kind of project. A typo in it silently
# installs fewer skills than intended, which is the hardest failure to notice:
# everything still works, just less.
head_ "profiles"
if ! compgen -G "profiles/*.txt" >/dev/null; then
  skip "no profiles defined"
else
  bad_profile=0
  for p in profiles/*.txt; do
    while IFS= read -r line || [ -n "$line" ]; do
      line="${line%%#*}"; line="$(printf '%s' "$line" | tr -d '[:space:]')"
      [ -z "$line" ] && continue
      case "$line" in
        @*)
          [ -f "profiles/${line#@}.txt" ] || { fail "$p includes a layer that does not exist: $line"; bad_profile=1; }
          continue ;;
        agent:*)
          [ -n "$(find agents -name "${line#agent:}.md" -print -quit 2>/dev/null)" ] \
            || { fail "$p names an agent that does not exist: ${line#agent:}"; bad_profile=1; }
          continue ;;
      esac
      [ -d "skills/$line" ] && continue
      found="$(find skills -mindepth 2 -maxdepth 3 -type d -name "$line" -exec test -f '{}/SKILL.md' ';' -print -quit)"
      [ -n "$found" ] || { fail "$p names something that is neither a collection nor a skill: $line"; bad_profile=1; }
    done < "$p"
  done
  [ "$bad_profile" -eq 0 ] && pass "every profile resolves ($(ls profiles/*.txt | wc -l) profile(s))"
fi

# --- canon: one skill per concern --------------------------------------------
# profiles/CANON.md picks one skill per concern and parks the rest as
# alternates. The point is fewer skills competing for the same trigger, and it
# only holds if nothing quietly routes back to an alternate. Column 3 of each
# table row is the canonical pick, column 4 the alternates.
head_ "canon"
CANON="profiles/CANON.md"
if [ ! -f "$CANON" ]; then
  skip "no $CANON"
else
  canon_col() { grep '^|' "$CANON" | awk -F'|' -v c="$1" '{print $c}' | grep -oE '`[a-z][a-z0-9-]+`' | tr -d '`' | sort -u; }
  canonical="$(canon_col 3)"; alternates="$(canon_col 4)"
  all_skills="$(find skills -mindepth 2 -maxdepth 3 -type d -exec test -f '{}/SKILL.md' ';' -print | xargs -n1 basename | sort -u)"
  layered="$(cat profiles/*.txt | sed 's/#.*//' | tr -d ' \t' | grep -vE '^(@|agent:|$)' | sort -u)"
  bad_canon=0

  while IFS= read -r n; do
    [ -z "$n" ] && continue
    grep -qxF "$n" <<<"$all_skills" || { fail "CANON picks a skill that does not exist: $n"; bad_canon=1; continue; }
    grep -qxF "$n" <<<"$layered"    || { fail "CANON picks $n, but no profile layer installs it"; bad_canon=1; }
    grep -qxF "$n" <<<"$alternates" && { fail "CANON lists $n as both canonical and alternate"; bad_canon=1; }
  done <<<"$canonical"

  while IFS= read -r n; do
    [ -z "$n" ] && continue
    # "Kept, not deleted" is the promise. An alternate that vanished breaks it.
    grep -qxF "$n" <<<"$all_skills" || { fail "CANON parks an alternate that is no longer in the repo: $n"; bad_canon=1; }
    grep -qxF "$n" <<<"$layered" && { fail "a profile layer installs $n, which CANON marks as an alternate"; bad_canon=1; }
    if grep -rqw --include='*.md' "\`$n\`" skills/martin 2>/dev/null; then
      fail "martin routes to $n, which CANON marks as an alternate: $(grep -rlw --include='*.md' "\`$n\`" skills/martin | tr '\n' ' ')"
      bad_canon=1
    fi
  done <<<"$alternates"

  [ "$bad_canon" -eq 0 ] && pass "$(wc -l <<<"$canonical") canonical, $(wc -l <<<"$alternates") alternates kept; no profile or martin file names an alternate"
fi

# --- shared references resolve once installed --------------------------------
# Skills link to ../<dir>/<file>.md. That only resolves if <dir> lands beside
# them, which is why install.sh installs *references dirs as siblings.
head_ "references"
bad_ref=0
while IFS= read -r f; do
  d="$(dirname "$f")"
  while IFS= read -r ref; do
    [ -z "$ref" ] && continue
    [ -f "$d/$ref" ] || { fail "broken reference: $f -> $ref"; bad_ref=1; }
  done < <(grep -oE '\.\./[a-z-]*references/[a-z0-9-]+\.md' "$f" | sort -u)
done < <(find skills -name SKILL.md)
[ "$bad_ref" -eq 0 ] && pass "every ../*references/ link resolves"

# --- README links ------------------------------------------------------------
head_ "readme"
bad_link=0
while IFS= read -r p; do
  [ -e "$p" ] || { fail "README links a path that does not exist: $p"; bad_link=1; }
done < <(grep -oE '\]\(([a-zA-Z][^):]*\.(md|sh|py|json)|[a-zA-Z][^):]*/)\)' README.md \
          | sed 's/^](//; s/)$//' | sort -u)
[ "$bad_link" -eq 0 ] && pass "every relative link in README resolves"

# --- summary -----------------------------------------------------------------
echo
if [ "$failures" -eq 0 ]; then
  echo "${grn}${bold}all checks passed${off}"
  exit 0
fi
echo "${red}${bold}$failures check(s) failed${off}"
exit 1
