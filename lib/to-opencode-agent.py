#!/usr/bin/env python3
"""Convert a Claude Code agent (ECC format) into an OpenCode agent.

The two formats are not compatible, and OpenCode does not degrade gracefully:
a single invalid agent file makes it reject its whole configuration, so every
field emitted here has been checked against `opencode debug agent`.

    Claude Code                     OpenCode
    ---------------------------     ------------------------------------------
    name: code-reviewer             (dropped - the filename is the identifier)
    color: red                      (dropped - OpenCode wants #rrggbb or an
                                     enum; a bare colour name is a hard error)
    model: sonnet                   (dropped - a bare alias is not a valid
                                     provider/model-id, and the upstream ECC
                                     OpenCode plugin omits it too, so agents
                                     inherit the user's configured default)
    tools: Read, Grep, Bash         tools: {read: true, grep: true, ...}
    (nothing)                       mode: subagent
    markdown body                   markdown body (becomes the prompt)

Unlike a skill, the result cannot be a symlink into this repo, so each file
carries a provenance marker naming the source it was generated from. install.sh
treats that marker as ownership and will not clobber a file that lacks it.

Usage:
    to-opencode-agent.py <src.md> <dest.md>
"""

import json
import os
import sys

# install.sh greps for this to tell its own output from a hand-written agent.
MARKER = "# generated-by: duendecillo2/skills"

# Claude Code tool names -> OpenCode tool ids. Anything absent from this map
# has no OpenCode equivalent (MCP tools such as mcp__context7__query-docs are
# addressed by a different naming scheme) and is reported rather than guessed.
TOOL_MAP = {
    "Read": "read",
    "Write": "write",
    "Edit": "edit",
    "Bash": "bash",
    "Grep": "grep",
    "Glob": "glob",
    "WebSearch": "websearch",
    "WebFetch": "webfetch",
}

# Withheld write access is a deliberate property of a reviewer agent, so it is
# stated rather than left to a default. Mirrors what the ECC plugin emits.
DENY_BY_DEFAULT = ("write", "edit")

# Dropped for the reasons in the module docstring.
DROP_KEYS = {"name", "color", "model"}


def split_frontmatter(text):
    """Return (frontmatter_lines, body). Raises if there is no frontmatter."""
    if not text.startswith("---\n"):
        raise ValueError("no YAML frontmatter")
    end = text.find("\n---\n", 3)
    if end == -1:
        raise ValueError("unterminated YAML frontmatter")
    return text[4:end].splitlines(), text[end + 5 :]


def parse_frontmatter(lines):
    """Parse flat `key: value` pairs.

    Every ECC agent uses flat inline scalars - verified across all 68 - so a
    full YAML parser would buy nothing. Splitting on the first colon keeps
    descriptions that contain colons intact.
    """
    out = {}
    for line in lines:
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep:
            raise ValueError(f"not a key: value pair: {line!r}")
        value = value.strip()
        # Unwrap a quoted scalar so it can be re-quoted safely on the way out.
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        out[key.strip()] = value
    return out


def convert_tools(raw):
    """`Read, Grep, Bash` -> {read: True, grep: True, bash: True, ...}"""
    granted, unmapped = [], []
    for name in (t.strip() for t in raw.split(",")):
        if not name:
            continue
        mapped = TOOL_MAP.get(name)
        if mapped is None:
            unmapped.append(name)
        else:
            granted.append(mapped)

    tools = {name: True for name in granted}
    for name in DENY_BY_DEFAULT:
        tools.setdefault(name, False)
    return tools, unmapped


def to_yaml_value(value):
    """Emit a scalar as JSON, which is a subset of YAML.

    Sidesteps quoting bugs around the em dashes, colons and apostrophes that
    appear in ECC descriptions.
    """
    return json.dumps(value, ensure_ascii=False)


def convert(text, source=None):
    """Return (opencode_markdown, unmapped_tool_names)."""
    fm_lines, body = split_frontmatter(text)
    fm = parse_frontmatter(fm_lines)

    if "description" not in fm:
        raise ValueError("missing required key: description")

    tools, unmapped = convert_tools(fm.get("tools", ""))

    # A YAML comment, so it never reaches the agent's prompt.
    marker = MARKER if source is None else f"{MARKER} from {source}"
    out = [
        "---",
        marker,
        "# edits here are lost on reinstall - change the source, then re-run install.sh",
        f"description: {to_yaml_value(fm['description'])}",
        "mode: subagent",
        "tools:",
    ]
    out += [f"  {name}: {str(value).lower()}" for name, value in tools.items()]

    # Preserve any key that is neither dropped nor already emitted, so an
    # upstream addition surfaces here instead of being silently discarded.
    for key, value in fm.items():
        if key not in DROP_KEYS and key not in {"description", "tools"}:
            out.append(f"{key}: {to_yaml_value(value)}")

    out.append("---")
    return "\n".join(out) + "\n" + body, unmapped


def main(argv):
    if len(argv) != 3:
        print(f"usage: {argv[0]} <src.md> <dest.md>", file=sys.stderr)
        return 2

    src, dest = argv[1], argv[2]
    label = os.path.join("agents", os.path.basename(os.path.dirname(src)), os.path.basename(src))
    try:
        with open(src, encoding="utf-8") as handle:
            converted, unmapped = convert(handle.read(), source=label)
    except (OSError, ValueError) as exc:
        print(f"{src}: {exc}", file=sys.stderr)
        return 1

    try:
        with open(dest, "w", encoding="utf-8") as handle:
            handle.write(converted)
    except OSError as exc:
        print(f"{dest}: {exc}", file=sys.stderr)
        return 1

    # Reported on stdout so the caller can surface it: a dropped tool means the
    # OpenCode agent is less capable than its Claude Code counterpart.
    if unmapped:
        print(f"unmapped-tools: {','.join(unmapped)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
