#!/usr/bin/env bash
# Install skills into Claude Code and/or OpenCode.
#
# Both tools read the same format: <skills-dir>/<skill-name>/SKILL.md
#   Claude Code -> ~/.claude/skills/
#   OpenCode    -> ~/.config/opencode/skill/
#
# Note: ~/.opencode/ is NOT OpenCode's config directory - it is where the ECC
# plugin installs itself. OpenCode's global config lives in ~/.config/opencode.
# Verified with `opencode debug skill`, which reports the resolved location of
# every skill it can see.
#
#   ./install.sh                      all collections, every tool detected
#   ./install.sh afrus ponytail       only these collections
#   ./install.sh --claude ecc         only Claude, only ecc
#   ./install.sh --copy               copy instead of symlink (default is symlink)
#   ./install.sh --dry-run            show what would happen
#   ./install.sh --list               list collections and skill counts
#
# Symlinks are the default so `git pull` updates every installed skill at once.

set -euo pipefail

SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/skills"
[ -d "$SRC" ] || { echo "FATAL: $SRC not found" >&2; exit 2; }

red=$'\033[31m'; grn=$'\033[32m'; yel=$'\033[33m'; dim=$'\033[2m'; bold=$'\033[1m'; off=$'\033[0m'

ALL_COLLECTIONS=()
for d in "$SRC"/*/; do ALL_COLLECTIONS+=("$(basename "$d")"); done

if [ "${1:-}" = "--list" ]; then
  for c in "${ALL_COLLECTIONS[@]}"; do
    printf "  %-12s %3d skills\n" "$c" "$(find "$SRC/$c" -maxdepth 2 -name SKILL.md | wc -l)"
  done
  exit 0
fi

MODE=symlink; DRY=0; WANT_CLAUDE=0; WANT_OPENCODE=0; COLLECTIONS=()
for a in "$@"; do
  case "$a" in
    --copy) MODE=copy ;;
    --symlink) MODE=symlink ;;
    --dry-run) DRY=1 ;;
    --claude) WANT_CLAUDE=1 ;;
    --opencode) WANT_OPENCODE=1 ;;
    -*) echo "unknown flag: $a" >&2; exit 2 ;;
    *) COLLECTIONS+=("$a") ;;
  esac
done

[ ${#COLLECTIONS[@]} -eq 0 ] && COLLECTIONS=("${ALL_COLLECTIONS[@]}")
for c in "${COLLECTIONS[@]}"; do
  [ -d "$SRC/$c" ] || { echo "${red}unknown collection: $c${off} (have: ${ALL_COLLECTIONS[*]})" >&2; exit 2; }
done

CLAUDE_DIR="$HOME/.claude/skills"
OPENCODE_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/opencode/skill"

# No explicit tool: install to whichever are present.
TARGETS=()
if [ "$WANT_CLAUDE" -eq 0 ] && [ "$WANT_OPENCODE" -eq 0 ]; then
  [ -d "$HOME/.claude" ] && TARGETS+=("$CLAUDE_DIR")
  [ -d "$(dirname "$OPENCODE_DIR")" ] && TARGETS+=("$OPENCODE_DIR")
  [ ${#TARGETS[@]} -eq 0 ] && { echo "${red}Found neither ~/.claude nor ~/.config/opencode.${off} Use --claude or --opencode to force." >&2; exit 2; }
else
  [ "$WANT_CLAUDE" -eq 1 ] && TARGETS+=("$CLAUDE_DIR")
  [ "$WANT_OPENCODE" -eq 1 ] && TARGETS+=("$OPENCODE_DIR")
fi

echo "${bold}mode:${off} $MODE   ${bold}collections:${off} ${COLLECTIONS[*]}"
echo "${bold}targets:${off} ${TARGETS[*]}"
[ "$DRY" -eq 1 ] && echo "${yel}dry run - nothing will be written${off}"
echo

installed=0; skipped=0; replaced=0
for target in "${TARGETS[@]}"; do
  echo "${bold}=== $target${off}"
  [ "$DRY" -eq 1 ] || mkdir -p "$target"
  for c in "${COLLECTIONS[@]}"; do
    for skilldir in "$SRC/$c"/*/; do
      name="$(basename "$skilldir")"
      [ -f "$skilldir/SKILL.md" ] || continue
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
  done
  echo
done

echo "${bold}--- summary ---${off}"
echo "${grn}installed:${off} $installed   ${dim}(of which refreshed: $replaced)${off}"
[ "$skipped" -gt 0 ] && echo "${yel}skipped:${off} $skipped unmanaged path(s) left untouched - remove them by hand to let this repo own them"
[ "$DRY" -eq 1 ] && echo "${yel}dry run - nothing was written${off}"

if [ "$DRY" -eq 0 ] && [ "$installed" -gt 0 ]; then
  echo
  echo "${dim}Verify:${off}"
  for t in "${TARGETS[@]}"; do
    case "$t" in
      *"/.claude/"*)  echo "  ${dim}Claude Code:${off} restart is not required - skills hot-load" ;;
      *"/opencode/"*) echo "  ${dim}OpenCode:${off}    opencode debug skill | grep <name>" ;;
    esac
  done
fi
exit 0
