#!/usr/bin/env bash
# PreToolUse guardrail: refuse destructive git commands before they run.
# Adapted from the `git-guardrails-claude-code` skill (mattpocock).
#
# Working solo, the agent is the only other party touching this repo, so the
# constraint has to live in the process rather than in a teammate noticing.
#
# What is blocked, and why: every pattern below either destroys uncommitted
# work or rewrites published history. None of them has a legitimate unattended
# use - when one is genuinely needed, the human runs it.
#
# What is deliberately NOT blocked: a plain `git push`. It is additive rather
# than destructive, and `martin-pr` already gates it behind an explicit "ask
# before pushing" approval. Blocking it here would only mean the approval you
# already gave gets refused a second time. Add "git push" to the list below if
# you would rather the agent never push at all.

INPUT=$(cat)
COMMAND=$(echo "$INPUT" | jq -r '.tool_input.command // empty')
[ -z "$COMMAND" ] && exit 0

DANGEROUS_PATTERNS=(
  "push --force"          # rewrites published history
  "push -f"
  "reset --hard"          # discards uncommitted work
  "git clean -f"          # deletes untracked files, including new work
  "git clean -fd"
  "git branch -D"         # drops an unmerged branch
  "git checkout \."       # discards every uncommitted change
  "git restore \."
  "git checkout -- \."
)

for pattern in "${DANGEROUS_PATTERNS[@]}"; do
  if echo "$COMMAND" | grep -qE "$pattern"; then
    echo "BLOCKED: '$COMMAND' matches the dangerous pattern '$pattern'. The user has prevented you from running this. Ask them to run it themselves if it is genuinely needed." >&2
    exit 2
  fi
done

exit 0
