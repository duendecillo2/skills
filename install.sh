#!/usr/bin/env bash
# Install skills into Claude Code, OpenCode, Codex and/or GitHub Copilot.
#
# All four read the same format: <skills-dir>/<skill-name>/SKILL.md
#   Claude Code    -> ~/.claude/skills/
#   OpenCode       -> ~/.config/opencode/skill/
#   Codex          -> ~/.codex/skills/  (or $CODEX_HOME/skills)
#   GitHub Copilot -> ~/.copilot/skills/
#
# Note: ~/.opencode/ is NOT OpenCode's config directory - it is where the ECC
# plugin installs itself. OpenCode's global config lives in ~/.config/opencode.
# Verified with `opencode api get /api/skill`, which reports the resolved path
# of every skill OpenCode can see.
#
# Subagents ship too, but they are NOT one portable format the way skills are:
# Claude Code takes them as-is, OpenCode needs them converted, and Codex and
# Copilot use schemas this script does not attempt. See the Agents section below.
#
#   ./install.sh                      all collections, every tool detected
#   ./install.sh martin ponytail      only these collections
#   ./install.sh --claude ecc         only Claude, only ecc
#   ./install.sh --codex vercel       only Codex, only vercel
#   ./install.sh --copilot vercel     only Copilot, only vercel
#   ./install.sh --no-agents          skills only, leave subagents alone
#   ./install.sh --copy               copy instead of symlink (default is symlink)
#   ./install.sh --dry-run            show what would happen
#   ./install.sh --list               list collections and skill counts
#
# Symlinks are the default so `git pull` updates every installed skill at once.
# OpenCode agents are the exception - they are generated, so re-run this after a
# pull to refresh them. martin-ctl is a Rust helper: normal installs build it
# with cargo (lib/build-martin-ctl.sh); --dry-run skips the build.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$ROOT/skills"
AGENTS_SRC="$ROOT/agents"
COMMANDS_SRC="$ROOT/commands"
CONVERTER="$ROOT/lib/to-opencode-agent.py"
BUILDER="$ROOT/lib/build-martin-ctl.sh"
[ -d "$SRC" ] || { echo "FATAL: $SRC not found" >&2; exit 2; }

red=$'\033[31m'; grn=$'\033[32m'; yel=$'\033[33m'; dim=$'\033[2m'; bold=$'\033[1m'; off=$'\033[0m'

ALL_COLLECTIONS=()
for d in "$SRC"/*/; do ALL_COLLECTIONS+=("$(basename "$d")"); done

if [ "${1:-}" = "--list" ]; then
  for c in "${ALL_COLLECTIONS[@]}"; do
    printf "  %-12s %3d skills\n" "$c" "$(find "$SRC/$c" -maxdepth 3 -name SKILL.md | wc -l)"
  done
  for d in "$AGENTS_SRC"/*/; do
    [ -d "$d" ] && printf "  %-12s %3d agents\n" "$(basename "$d")" "$(find "$d" -maxdepth 1 -name '*.md' | wc -l)"
  done
  exit 0
fi

MODE=symlink; DRY=0; WANT_AGENTS=1; PROFILE=""; WANT_CLAUDE=0; WANT_OPENCODE=0; WANT_CODEX=0; WANT_COPILOT=0; COLLECTIONS=()
want_profile=0
for a in "$@"; do
  if [ "$want_profile" -eq 1 ]; then PROFILE="$a"; want_profile=0; continue; fi
  case "$a" in
    --copy) MODE=copy ;;
    --symlink) MODE=symlink ;;
    --dry-run) DRY=1 ;;
    --no-agents) WANT_AGENTS=0 ;;
    --profile) want_profile=1 ;;
    --profile=*) PROFILE="${a#--profile=}" ;;
    --claude) WANT_CLAUDE=1 ;;
    --opencode) WANT_OPENCODE=1 ;;
    --codex) WANT_CODEX=1 ;;
    --copilot) WANT_COPILOT=1 ;;
    -*) echo "unknown flag: $a" >&2; exit 2 ;;
    *) COLLECTIONS+=("$a") ;;
  esac
done

[ "$want_profile" -eq 1 ] && { echo "${red}--profile needs a name${off}" >&2; exit 2; }
if [ -n "$PROFILE" ] && [ ${#COLLECTIONS[@]} -gt 0 ]; then
  echo "${red}--profile and a collection list are two ways to answer the same question${off} - pick one" >&2; exit 2
fi

if [ -z "$PROFILE" ] && [ ${#COLLECTIONS[@]} -eq 0 ]; then
  COLLECTIONS=("${ALL_COLLECTIONS[@]}")
fi
for c in "${COLLECTIONS[@]}"; do
  [ -d "$SRC/$c" ] || { echo "${red}unknown collection: $c${off} (have: ${ALL_COLLECTIONS[*]})" >&2; exit 2; }
done

CLAUDE_DIR="$HOME/.claude/skills"
OPENCODE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/opencode/skill"
CODEX_DIR="${CODEX_HOME:-$HOME/.codex}/skills"
COPILOT_DIR="$HOME/.copilot/skills"

# TOOLS runs parallel to TARGETS: agents need a per-tool decision, and the tool
# cannot be recovered from the path once $CODEX_HOME moves it somewhere else.
TARGETS=(); TOOLS=()
add_target() { TARGETS+=("$2"); TOOLS+=("$1"); }

# No explicit tool: install to whichever are present.
if [ "$WANT_CLAUDE" -eq 0 ] && [ "$WANT_OPENCODE" -eq 0 ] && [ "$WANT_CODEX" -eq 0 ] && [ "$WANT_COPILOT" -eq 0 ]; then
  [ -d "$HOME/.claude" ] && add_target claude "$CLAUDE_DIR"
  [ -d "$(dirname "$OPENCODE_DIR")" ] && add_target opencode "$OPENCODE_DIR"
  [ -d "$(dirname "$CODEX_DIR")" ] && add_target codex "$CODEX_DIR"
  [ -d "$(dirname "$COPILOT_DIR")" ] && add_target copilot "$COPILOT_DIR"
  [ ${#TARGETS[@]} -eq 0 ] && { echo "${red}Found none of ~/.claude, ~/.config/opencode, ~/.codex, ~/.copilot.${off} Use --claude, --opencode, --codex or --copilot to force." >&2; exit 2; }
else
  [ "$WANT_CLAUDE" -eq 1 ] && add_target claude "$CLAUDE_DIR"
  [ "$WANT_OPENCODE" -eq 1 ] && add_target opencode "$OPENCODE_DIR"
  [ "$WANT_CODEX" -eq 1 ] && add_target codex "$CODEX_DIR"
  [ "$WANT_COPILOT" -eq 1 ] && add_target copilot "$COPILOT_DIR"
fi

if [ -n "$PROFILE" ]; then
  echo "${bold}mode:${off} $MODE   ${bold}profile:${off} $PROFILE"
else
  echo "${bold}mode:${off} $MODE   ${bold}collections:${off} ${COLLECTIONS[*]}"
fi
echo "${bold}targets:${off} ${TARGETS[*]}"
[ "$DRY" -eq 1 ] && echo "${yel}dry run - nothing will be written${off}"
echo

BUILT_MARTIN=0
if [ "$DRY" -eq 0 ] && [ -x "$BUILDER" ] && [ -f "$ROOT/tools/martin-ctl/Cargo.toml" ]; then
  echo "${dim}building martin-ctl (rust release)...${off}"
  "$BUILDER"
  BUILT_MARTIN=1
fi

# --- resolve what to install, once -------------------------------------------
# A skill dir sits either directly in the collection or one level down, in a
# collection grouped by function (<collection>/<group>/<skill>/). Either way it
# installs flat, because that is the only layout the tools read.
#
# Shared payload is not a skill: skills link to ../<dir>/<file>.md, and that only
# resolves once <dir> lands beside them. Matching any name ending in "references"
# lets a second collection ship one as <collection>-references instead of
# colliding on the single flat "references".
collection_entries() {
  find "$SRC/$1" -mindepth 1 -maxdepth 2 -type d -exec test -f '{}/SKILL.md' ';' -print | sort
  for shared in "$SRC/$1"/*references; do [ -d "$shared" ] && echo "$shared"; done
}

# The shared references belonging to whichever collection owns this skill dir.
shared_for() {
  local coll="$SRC/$(printf '%s' "${1#"$SRC"/}" | cut -d/ -f1)"
  for shared in "$coll"/*references; do [ -d "$shared" ] && echo "$shared"; done
}

ENTRIES=(); PROFILE_AGENTS=(); read_layers=" "

# Reads one profile file into ENTRIES and PROFILE_AGENTS. A line is one of:
#   <collection>   the whole collection
#   <skill>        just that skill. Names are unique across collections -
#                  lib/validate.sh enforces it - so a bare name is unambiguous,
#                  which is what lets a profile trim *inside* ecc's 281
#   @<layer>       another file in profiles/, read in place. This is how ts-web
#                  and py-web share core, web-react and data instead of each
#                  carrying a copy that drifts
#   agent:<name>   one agent. A profile installs exactly the agents it lists
read_profile() {
  local name="$1" from="$2" pfile="$ROOT/profiles/$1.txt" line d
  if [ ! -f "$pfile" ]; then
    echo "${red}unknown profile: $name${off}${from:+ (included from $from)}" >&2
    echo "available: $(ls "$ROOT/profiles"/*.txt 2>/dev/null | xargs -n1 basename | sed 's/\.txt$//' | tr '\n' ' ')" >&2
    exit 2
  fi
  # A layer read twice - two profiles both pulling in core, or a cycle - is read once.
  case "$read_layers" in *" $name "*) return ;; esac
  read_layers="$read_layers$name "

  while IFS= read -r line || [ -n "$line" ]; do
    line="${line%%#*}"; line="$(printf '%s' "$line" | tr -d '[:space:]')"
    [ -z "$line" ] && continue
    case "$line" in
      @*)
        read_profile "${line#@}" "$name" ;;
      agent:*)
        d="${line#agent:}"
        [ -n "$(find "$AGENTS_SRC" -name "$d.md" -print -quit 2>/dev/null)" ] \
          || { echo "${red}profile $name names an agent that does not exist: $d${off}" >&2; exit 2; }
        PROFILE_AGENTS+=("$d") ;;
      *)
        if [ -d "$SRC/$line" ]; then
          while IFS= read -r d; do ENTRIES+=("$d"); done < <(collection_entries "$line")
        else
          d="$(find "$SRC" -mindepth 2 -maxdepth 3 -type d -name "$line" -exec test -f '{}/SKILL.md' ';' -print | head -1)"
          [ -n "$d" ] || { echo "${red}profile $name names something that is neither a collection nor a skill: $line${off}" >&2; exit 2; }
          ENTRIES+=("$d")
          while IFS= read -r s; do ENTRIES+=("$s"); done < <(shared_for "$d")
        fi ;;
    esac
  done < "$pfile"
}

if [ -n "$PROFILE" ]; then
  read_profile "$PROFILE" ""
else
  for c in "${COLLECTIONS[@]}"; do
    while IFS= read -r d; do ENTRIES+=("$d"); done < <(collection_entries "$c")
  done
fi

# A profile may name a skill and its collection, or two skills sharing one
# references dir. Installing the same path twice is harmless but the counts lie.
mapfile -t ENTRIES < <(printf '%s\n' "${ENTRIES[@]}" | awk 'NF && !seen[$0]++')
[ ${#ENTRIES[@]} -eq 0 ] && { echo "${red}nothing to install${off}" >&2; exit 2; }
if [ ${#PROFILE_AGENTS[@]} -gt 0 ]; then
  mapfile -t PROFILE_AGENTS < <(printf '%s\n' "${PROFILE_AGENTS[@]}" | awk 'NF && !seen[$0]++')
fi

# The names this run wants present, for the sync below.
WANTED_SKILLS=" $(for e in "${ENTRIES[@]}"; do printf '%s ' "$(basename "$e")"; done)"
WANTED_AGENTS=" ${PROFILE_AGENTS[*]:-} "

installed=0; skipped=0; replaced=0; pruned=0
c_installed=0; c_skipped=0; c_pruned=0
for ti in "${!TARGETS[@]}"; do
  target="${TARGETS[$ti]}"
  tool="${TOOLS[$ti]}"
  echo "${bold}=== $target${off} ${dim}(skills)${off}"
  [ "$DRY" -eq 1 ] || mkdir -p "$target"
  for skilldir in "${ENTRIES[@]}"; do
    name="$(basename "$skilldir")"
    c="$(printf '%s' "${skilldir#"$SRC"/}" | cut -d/ -f1)"
    dest="$target/$name"

    if [ -e "$dest" ] || [ -L "$dest" ]; then
      # Ours already (symlink into this repo)? Refresh it. Someone else's? Leave it alone.
      if [ -L "$dest" ] && [[ "$(readlink -f "$dest")" == "$SRC"/* ]]; then
        [ "$DRY" -eq 1 ] || { rm -f "$dest"; }
        replaced=$((replaced + 1))
      else
        echo "  ${yel}SKIP${off} $name ${dim}(already exists and is not managed by this repo)${off}"
        skipped=$((skipped + 1)); continue
      fi
    fi

    if [ "$DRY" -eq 1 ]; then
      echo "  ${dim}would install${off} $name ${dim}<- $c${off}"
    elif [ "$MODE" = symlink ]; then
      ln -s "${skilldir%/}" "$dest"
    else
      cp -r "${skilldir%/}" "$dest"
    fi
    installed=$((installed + 1))
  done

  # A profile describes the whole installed set, not an addition to it -
  # otherwise switching from ts-web to py-web would leave every Nest skill
  # behind. Only symlinks into this repo are ours to remove; anything else in
  # the directory was put there by someone else and stays.
  if [ -n "$PROFILE" ] && [ -d "$target" ]; then
    for existing in "$target"/*; do
      [ -L "$existing" ] || continue
      [[ "$(readlink -f "$existing")" == "$SRC"/* ]] || continue
      name="$(basename "$existing")"
      case "$WANTED_SKILLS" in *" $name "*) continue ;; esac
      if [ "$DRY" -eq 1 ]; then
        echo "  ${dim}would remove${off} $name ${dim}(not in profile $PROFILE)${off}"
      else
        rm -f "$existing"
      fi
      pruned=$((pruned + 1))
    done
  fi
  echo

  # OpenCode skills are not slash commands the way Claude Code's are. Every
  # installed skill also gets an OpenCode command that loads it, so it appears
  # in the `/` picker; curated commands/ files override the generic one where
  # a better description matters.
  if [ "$tool" = opencode ]; then
    command_dir="$(dirname "$target")/commands"
    gen_mark="<!-- generated-by: duendecillo2/skills -->"
    echo "${bold}=== $command_dir${off} ${dim}(commands)${off}"
    [ "$DRY" -eq 1 ] || mkdir -p "$command_dir"

    # Curated commands first (martin).
    if [ -d "$COMMANDS_SRC" ]; then
      for src_cmd in "$COMMANDS_SRC"/*/*.md; do
        [ -f "$src_cmd" ] || continue
        name="$(basename "$src_cmd" .md)"
        # A command belongs to a skill. If the profile did not install that
        # skill, the command is not installed either.
        case "$WANTED_SKILLS" in *" $name "*) ;; *) continue ;; esac
        c="$(basename "$(dirname "$src_cmd")")"
        dest="$command_dir/$name.md"

        if [ -e "$dest" ] || [ -L "$dest" ]; then
          if [ -L "$dest" ] && [[ "$(readlink -f "$dest")" == "$COMMANDS_SRC"/* ]]; then
            [ "$DRY" -eq 1 ] || rm -f "$dest"
          elif grep -qF "$gen_mark" "$dest" 2>/dev/null; then
            [ "$DRY" -eq 1 ] || rm -f "$dest"
          else
            echo "  ${yel}SKIP${off} $name ${dim}(already exists and is not managed by this repo)${off}"
            c_skipped=$((c_skipped + 1)); continue
          fi
        fi

        if [ "$DRY" -eq 1 ]; then
          echo "  ${dim}would install${off} /$name ${dim}<- $c${off}"
        elif [ "$MODE" = symlink ]; then
          ln -s "$src_cmd" "$dest"
        else
          cp "$src_cmd" "$dest"
        fi
        c_installed=$((c_installed + 1))
      done
    fi

    # Generic commands for every other installed skill.
    for skilldir in "${ENTRIES[@]}"; do
      [ -f "$skilldir/SKILL.md" ] || continue
      name="$(basename "$skilldir")"
      case "$WANTED_SKILLS" in *" $name "*) ;; *) continue ;; esac
      if [ -d "$COMMANDS_SRC" ] && find "$COMMANDS_SRC" -mindepth 2 -maxdepth 2 -name "$name.md" -print -quit | grep -q .; then
        continue
      fi
      dest="$command_dir/$name.md"

      if [ -e "$dest" ] || [ -L "$dest" ]; then
        if { [ -L "$dest" ] && [[ "$(readlink -f "$dest")" == "$COMMANDS_SRC"/* ]]; } \
           || grep -qF "$gen_mark" "$dest" 2>/dev/null; then
          [ "$DRY" -eq 1 ] || rm -f "$dest"
        else
          echo "  ${yel}SKIP${off} $name ${dim}(already exists and is not managed by this repo)${off}"
          c_skipped=$((c_skipped + 1)); continue
        fi
      fi

      if [ "$DRY" -eq 1 ]; then
        echo "  ${dim}would install${off} /$name ${dim}<- generated${off}"
      else
        cat > "$dest" <<EOF
---
description: "Load the $name skill"
---

$gen_mark
Load and follow the \`$name\` skill exactly.
EOF
      fi
      c_installed=$((c_installed + 1))
    done

    if [ -n "$PROFILE" ] && [ -d "$command_dir" ]; then
      for existing in "$command_dir"/*.md; do
        [ -e "$existing" ] || [ -L "$existing" ] || continue
        ours=0
        if [ -L "$existing" ] && [[ "$(readlink -f "$existing")" == "$COMMANDS_SRC"/* ]]; then ours=1; fi
        if grep -qF "$gen_mark" "$existing" 2>/dev/null; then ours=1; fi
        [ "$ours" -eq 1 ] || continue
        name="$(basename "$existing" .md)"
        case "$WANTED_SKILLS" in *" $name "*) continue ;; esac
        if [ "$DRY" -eq 1 ]; then
          echo "  ${dim}would remove${off} /$name ${dim}(not in profile $PROFILE)${off}"
        else
          rm -f "$existing"
        fi
        c_pruned=$((c_pruned + 1))
      done
    fi
    echo
  fi
done

# ---------------------------------------------------------------------------
# Agents
#
# Skills are one format everywhere. Agents are not, so this cannot be the same
# loop:
#   Claude Code - the vendored format is native. Symlink it.
#   OpenCode    - a different schema. `tools: Read, Grep` is a hard error, and
#                 one bad file invalidates the whole config, so every agent is
#                 converted through lib/to-opencode-agent.py rather than linked.
#                 Agents the ECC OpenCode plugin already registers are left to
#                 it - two definitions of one agent only drift apart.
#   Codex       - TOML, and a different schema again. Not attempted.
#   Copilot     - no documented per-user agents directory. Not attempted.
# ---------------------------------------------------------------------------
a_installed=0; a_skipped=0; a_converted=0; a_pruned=0; a_unsupported=()

# Ours: a symlink into this repo (Claude Code) or a file the converter stamped
# (OpenCode). Anything else in an agents directory belongs to the user.
agent_is_ours() {
  { [ -L "$1" ] && [[ "$(readlink -f "$1")" == "$AGENTS_SRC"/* ]]; } \
    || grep -q "generated-by: duendecillo2/skills" "$1" 2>/dev/null
}

if [ "$WANT_AGENTS" -eq 1 ] && [ -d "$AGENTS_SRC" ]; then
  agent_collections=()
  for d in "$AGENTS_SRC"/*/; do [ -d "$d" ] && agent_collections+=("$(basename "$d")"); done

  for i in "${!TARGETS[@]}"; do
    tool="${TOOLS[$i]}"
    case "$tool" in
      claude)   adir="$HOME/.claude/agents" ;;
      opencode) adir="${XDG_CONFIG_HOME:-$HOME/.config}/opencode/agent" ;;
      *)        a_unsupported+=("$tool"); continue ;;
    esac

    # OpenCode needs a converter; without python3 say so instead of quietly
    # installing nothing.
    if [ "$tool" = opencode ] && ! command -v python3 >/dev/null 2>&1; then
      echo "${bold}=== $adir${off} ${dim}(agents)${off}"
      echo "  ${yel}SKIP${off} ${dim}all - python3 not found, and OpenCode needs the format converted${off}"
      echo
      continue
    fi

    # Names the ECC plugin already registers, read from its own config.
    plugin_agents=""
    if [ "$tool" = opencode ] && [ -f "$HOME/.opencode/opencode.json" ]; then
      plugin_agents="$(python3 -c '
import json, sys
try:
    cfg = json.load(open(sys.argv[1]))
except Exception:
    sys.exit(0)
print("\n".join(cfg.get("agent") or {}))
' "$HOME/.opencode/opencode.json" 2>/dev/null || true)"
    fi

    echo "${bold}=== $adir${off} ${dim}(agents)${off}"
    [ "$DRY" -eq 1 ] || mkdir -p "$adir"

    for c in "${agent_collections[@]}"; do
      for src_agent in "$AGENTS_SRC/$c"/*.md; do
        [ -f "$src_agent" ] || continue
        name="$(basename "$src_agent" .md)"
        dest="$adir/$name.md"

        # A profile installs exactly the agents it lists; the sync below
        # removes the rest.
        if [ -n "$PROFILE" ]; then
          case "$WANTED_AGENTS" in *" $name "*) ;; *) continue ;; esac
        fi

        if [ -n "$plugin_agents" ] && grep -qxF "$name" <<<"$plugin_agents"; then
          echo "  ${dim}skip${off} $name ${dim}(the ECC OpenCode plugin already provides it)${off}"
          continue
        fi

        if [ -e "$dest" ] || [ -L "$dest" ]; then
          if agent_is_ours "$dest"; then
            [ "$DRY" -eq 1 ] || rm -f "$dest"
          else
            echo "  ${yel}SKIP${off} $name ${dim}(already exists and is not managed by this repo)${off}"
            a_skipped=$((a_skipped + 1)); continue
          fi
        fi

        if [ "$tool" = opencode ]; then
          if [ "$DRY" -eq 1 ]; then
            echo "  ${dim}would convert${off} $name ${dim}<- $c${off}"
          else
            if ! out="$(python3 "$CONVERTER" "$src_agent" "$dest" 2>&1)"; then
              echo "  ${red}FAIL${off} $name ${dim}${out}${off}"
              continue
            fi
            # A dropped tool means this agent is weaker than its Claude twin.
            [ -n "$out" ] && echo "  ${yel}note${off} $name ${dim}${out}${off}"
          fi
          a_converted=$((a_converted + 1))
        elif [ "$DRY" -eq 1 ]; then
          echo "  ${dim}would install${off} $name ${dim}<- $c${off}"
        elif [ "$MODE" = symlink ]; then
          ln -s "$src_agent" "$dest"
        else
          cp "$src_agent" "$dest"
        fi
        a_installed=$((a_installed + 1))
      done
    done

    if [ -n "$PROFILE" ] && [ -d "$adir" ]; then
      for existing in "$adir"/*.md; do
        [ -e "$existing" ] || [ -L "$existing" ] || continue
        agent_is_ours "$existing" || continue
        name="$(basename "$existing" .md)"
        case "$WANTED_AGENTS" in *" $name "*) continue ;; esac
        if [ "$DRY" -eq 1 ]; then
          echo "  ${dim}would remove${off} $name ${dim}(not in profile $PROFILE)${off}"
        else
          rm -f "$existing"
        fi
        a_pruned=$((a_pruned + 1))
      done
    fi
    echo
  done
fi

echo "${bold}--- summary ---${off}"
[ "$BUILT_MARTIN" -eq 1 ] && echo "${grn}martin-ctl:${off} rust release binary ready"
echo "${grn}skills installed:${off} $installed   ${dim}(of which refreshed: $replaced)${off}"
[ "$skipped" -gt 0 ] && echo "${yel}skills skipped:${off} $skipped unmanaged path(s) left untouched - remove them by hand to let this repo own them"
[ "$pruned" -gt 0 ] && echo "${grn}skills removed:${off} $pruned no longer in profile $PROFILE ${dim}(still in the repo - reinstall any time)${off}"
if [ $((c_installed + c_skipped + c_pruned)) -gt 0 ]; then
  echo "${grn}OpenCode commands:${off} $c_installed installed   ${dim}(slash commands that load a skill)${off}"
  [ "$c_skipped" -gt 0 ] && echo "${yel}commands skipped:${off} $c_skipped unmanaged path(s) left untouched"
  [ "$c_pruned" -gt 0 ] && echo "${grn}commands removed:${off} $c_pruned no longer in profile $PROFILE"
fi
if [ "$WANT_AGENTS" -eq 1 ] && [ -d "$AGENTS_SRC" ]; then
  echo "${grn}agents installed:${off} $a_installed   ${dim}(of which converted for OpenCode: $a_converted)${off}"
  [ "$a_skipped" -gt 0 ] && echo "${yel}agents skipped:${off} $a_skipped unmanaged path(s) left untouched"
  [ "$a_pruned" -gt 0 ] && echo "${grn}agents removed:${off} $a_pruned no longer in profile $PROFILE"
  [ ${#a_unsupported[@]} -gt 0 ] && echo "${yel}agents not installed for:${off} $(printf '%s ' "${a_unsupported[@]}")${dim}- incompatible agent format, see README${off}"
fi
[ "$DRY" -eq 1 ] && echo "${yel}dry run - nothing was written${off}"

if [ "$DRY" -eq 0 ] && [ $((installed + c_installed + a_installed)) -gt 0 ]; then
  echo
  echo "${dim}Verify:${off}"
  for t in "${TOOLS[@]}"; do
    case "$t" in
      claude)   echo "  ${dim}Claude Code:${off} restart is not required - skills hot-load" ;;
      opencode) echo "  ${dim}OpenCode:${off}    opencode api get /api/skill | grep <name>; opencode api get /api/command" ;;
      codex)    echo "  ${dim}Codex:${off}       ls $CODEX_DIR - built-ins live beside it under .system/" ;;
      copilot)  echo "  ${dim}GitHub Copilot:${off} ls $COPILOT_DIR" ;;
    esac
  done
fi
exit 0
