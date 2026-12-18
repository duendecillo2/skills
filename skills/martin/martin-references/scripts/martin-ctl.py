#!/usr/bin/env python3
"""Deterministic helpers for the martin workflow.

Keep mechanical work out of the model: context, base branch, path routing,
state path, and pre-PR checks (clean tree, verified SHA, base drift).

Usage:
  martin-ctl.py context [--root DIR] [--repo NAME]
  martin-ctl.py state   [--root DIR] [--branch BRANCH]
  martin-ctl.py route   [--root DIR] [--repo NAME] [--files FILE ...]
  martin-ctl.py pre-pr  [--root DIR] [--repo NAME] [--state FILE] [--no-fetch]
"""
from __future__ import annotations

import argparse
import fnmatch
import json
import os
import re
import subprocess
import sys
from collections import Counter, OrderedDict
from pathlib import Path

ROOT_DEFAULT = None


def run(cmd, cwd=None, timeout=20):
    try:
        return subprocess.run(
            cmd, cwd=cwd, text=True, capture_output=True, timeout=timeout
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return subprocess.CompletedProcess(cmd, 124, "", str(exc))


def git(repo, *args, timeout=20):
    return run(["git", "-C", str(repo), *args], timeout=timeout)


def read_json(path):
    try:
        data = json.loads(Path(path).read_text())
    except Exception:
        return {}
    return {k: v for k, v in data.items() if not k.startswith("_") and isinstance(v, dict)}


def slug_from_repo(repo_dir):
    res = git(repo_dir, "remote", "get-url", "origin")
    if res.returncode == 0:
        url = res.stdout.strip()
        m = re.search(r"[:/]([^/:]+/[^/:]+?)(?:\.git)?$", url)
        if m:
            return m.group(1)
    return Path(repo_dir).name


def repo_default_branch(repo_dir, slug):
    if not slug:
        return None
    res = run(
        ["gh", "repo", "view", slug, "--json", "defaultBranchRef", "--jq", ".defaultBranchRef.name"],
        timeout=10,
    )
    if res.returncode == 0:
        value = res.stdout.strip()
        if value and value != "null":
            return value
    return None


def discover_repos(root, registry):
    if registry:
        out = []
        for name, cfg in registry.items():
            candidate = Path(root) / name
            out.append((name, candidate, cfg))
        if len(out) == 1 and not out[0][1].exists():
            if git(root, "rev-parse", "--is-inside-work-tree").returncode == 0:
                out[0] = (out[0][0], Path(root), out[0][2])
        return out
    if git(root, "rev-parse", "--is-inside-work-tree").returncode == 0:
        label = Path(root).name or "repo"
        return [(label, Path(root), {})]
    return []


def repo_info(name, path, cfg):
    if not path.exists():
        return {"name": name, "error": "missing-dir"}
    if git(path, "rev-parse", "--is-inside-work-tree").returncode != 0:
        return {"name": name, "error": "not-a-git-repo"}
    slug = str(cfg.get("slug") or slug_from_repo(path))
    base = cfg.get("base")
    source = "registry" if base else "missing"
    if not base:
        base = repo_default_branch(path, slug)
        if base:
            source = "repo-default"
    branch = git(path, "rev-parse", "--abbrev-ref", "HEAD")
    branch = branch.stdout.strip() if branch.returncode == 0 else "?"
    head = git(path, "rev-parse", "--short=12", "HEAD")
    head = head.stdout.strip() if head.returncode == 0 else "?"
    status = git(path, "status", "--porcelain")
    dirty = "yes" if (status.returncode != 0 or status.stdout.strip()) else "no"
    return {
        "name": name,
        "path": path,
        "slug": slug,
        "base": base,
        "base_source": source,
        "branch": branch,
        "head": head,
        "dirty": dirty,
    }


def current_state_slug(infos):
    branches = [i.get("branch") for i in infos if i.get("branch") and i.get("branch") != "?"]
    branch = branches[0] if branches else "run"
    return branch.replace("/", "__")


def cmd_context(args):
    root = Path(args.root or os.getcwd()).resolve()
    reg = read_json(root / ".claude/repos.json")
    repos = discover_repos(root, reg)
    infos = [repo_info(n, p, c) for n, p, c in repos]
    if args.repo:
        infos = [i for i in infos if i["name"] == args.repo]
    if not infos:
        print("error=no-git-repo")
        return 1
    print(f"root={root}")
    print(f"registry={'yes' if reg else 'no'}")
    print("repos:")
    for i in infos:
        if i.get("error"):
            print(f"  {i['name']} error={i['error']}")
            continue
        print(
            f"  {i['name']} slug={i['slug']} base={i['base'] or '?'} base_source={i['base_source']} "
            f"branch={i['branch']} head={i['head']} dirty={i['dirty']}"
        )
    state = root / ".claude/runs" / f"{current_state_slug(infos)}.md"
    print(f"state={state}")
    return 0 if all(not i.get("error") for i in infos) else 1


def ensure_git_exclude(root: Path):
    res = git(root, "rev-parse", "--show-toplevel")
    if res.returncode != 0:
        return
    top = Path(res.stdout.strip())
    if top.resolve() != root.resolve():
        return
    exclude = top / ".git/info/exclude"
    exclude.parent.mkdir(parents=True, exist_ok=True)
    try:
        text = exclude.read_text() if exclude.exists() else ""
    except Exception:
        text = ""
    if ".claude/runs/" not in text.splitlines():
        sep = "" if (not text or text.endswith("\n")) else "\n"
        exclude.write_text(text + sep + ".claude/runs/\n")


def cmd_state(args):
    root = Path(args.root or os.getcwd()).resolve()
    reg = read_json(root / ".claude/repos.json")
    infos = [repo_info(n, p, c) for n, p, c in discover_repos(root, reg)]
    slug = args.branch.replace("/", "__") if args.branch else current_state_slug(infos)
    ensure_git_exclude(root)
    path = root / ".claude/runs" / f"{slug}.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    print(str(path))
    return 0


def changed_files(repo: Path, base: str | None, explicit_files):
    if explicit_files:
        return sorted(set(explicit_files))
    files = set()
    refs = []
    if base:
        for candidate in (f"origin/{base}", base):
            if git(repo, "rev-parse", "--verify", "--quiet", candidate).returncode == 0:
                refs.append(candidate)
                break
    if refs:
        mb = git(repo, "merge-base", "HEAD", refs[0])
        if mb.returncode == 0:
            out = git(repo, "diff", "--name-only", f"{mb.stdout.strip()}...HEAD")
            if out.returncode == 0:
                files.update(x for x in out.stdout.splitlines() if x)
    for cmd in (
        ["diff", "--name-only"],
        ["diff", "--cached", "--name-only"],
        ["ls-files", "--others", "--exclude-standard"],
    ):
        out = git(repo, *cmd)
        if out.returncode == 0:
            files.update(x for x in out.stdout.splitlines() if x)
    return sorted(files)


def diff_metrics(repo: Path, base: str | None):
    refs = []
    if base:
        for candidate in (f"origin/{base}", base):
            if git(repo, "rev-parse", "--verify", "--quiet", candidate).returncode == 0:
                refs.append(candidate)
                break
    if not refs:
        return {"added": 0, "deleted": 0, "text": ""}
    mb = git(repo, "merge-base", "HEAD", refs[0])
    if mb.returncode != 0:
        return {"added": 0, "deleted": 0, "text": ""}
    num = git(repo, "diff", "--numstat", f"{mb.stdout.strip()}...HEAD")
    added = deleted = 0
    if num.returncode == 0:
        for line in num.stdout.splitlines():
            parts = line.split("\t")
            if len(parts) >= 2 and parts[0].isdigit() and parts[1].isdigit():
                added += int(parts[0])
                deleted += int(parts[1])
    diff = git(repo, "diff", "-U3", f"{mb.stdout.strip()}...HEAD")
    return {"added": added, "deleted": deleted, "text": diff.stdout if diff.returncode == 0 else ""}


def route_for_files(files, repo: Path):
    skills = []
    reviewers = []
    triggers = []

    def add_skill(*names):
        for name in names:
            if name and name not in skills:
                skills.append(name)

    def add_reviewer(*names):
        for name in names:
            if name and name not in reviewers:
                reviewers.append(name)

    def add_trigger(name):
        if name not in triggers:
            triggers.append(name)

    has_components_json = (repo / "components.json").exists()
    for raw in files:
        f = raw.replace(os.sep, "/")
        lf = f.lower()
        if not f:
            continue
        if f.endswith((".tsx", ".jsx")) or "/components/" in lf or lf.startswith("components/"):
            add_skill("react-patterns")
            add_reviewer("react-reviewer")
            add_trigger("ui")
            if f.endswith(".tsx") and has_components_json:
                add_skill("shadcn")
        if f.endswith(".vue"):
            add_skill("vue-patterns")
            add_reviewer("vue-reviewer")
            add_trigger("ui")
        if re.search(r"(^|/)(app|pages)/|next\.config\.|middleware\.(ts|js)$", lf):
            add_skill("nextjs-turbopack", "react-patterns")
            add_reviewer("react-reviewer")
        if re.search(r"(^|/)(controllers?|services?|providers?|modules?|dto|guards?|interceptors?|pipes?)(/|\.)|\.(controller|service|module|guard|interceptor|pipe|dto)\.ts$", lf):
            add_skill("nestjs-patterns", "backend-patterns")
            add_reviewer("typescript-reviewer")
        if lf.endswith((".ts", ".tsx", ".js", ".jsx")):
            add_skill("typescript-advanced-types")
            add_reviewer("typescript-reviewer")
        if lf.endswith(".py"):
            add_skill("python-patterns")
            add_reviewer("python-reviewer")
            if re.search(r"(^|/)(tests?)/|test_.*\.py$|_test\.py$", lf):
                add_skill("python-testing")
            if (repo / "manage.py").exists() or "django" in lf:
                add_skill("django-patterns")
                add_reviewer("django-reviewer")
        if lf.endswith((".sql",)) or re.search(r"(^|/)migrations?/|(^|/)schema\.", lf):
            add_skill("supabase-postgres-best-practices", "database-migrations")
            add_reviewer("database-reviewer")
            add_trigger("database")
        if re.search(r"redis|cache", lf):
            add_skill("redis-patterns")
        if re.search(r"(^|/)dockerfile|docker-compose|compose\.ya?ml$", lf):
            add_skill("docker-patterns")
        if lf.startswith(".github/workflows/"):
            add_skill("ci-cd-and-automation")
        if re.search(r"(^|/)(auth|session|token|password|oauth|rbac|permissions?|roles?|secrets?|security|guards?)(/|\.|-)|auth", lf):
            add_skill("auth-implementation-patterns", "security-and-hardening")
            add_reviewer("security-reviewer")
            add_trigger("security")
        if re.search(r"\.(test|spec)\.[a-z0-9]+$|(^|/)tests?/", lf):
            if lf.endswith((".ts", ".tsx", ".js", ".jsx")):
                add_skill("test-driven-development")
            add_trigger("tests")
    return skills, reviewers, triggers


def cmd_route(args):
    root = Path(args.root or os.getcwd()).resolve()
    reg = read_json(root / ".claude/repos.json")
    repos = discover_repos(root, reg)
    if args.repo:
        repos = [r for r in repos if r[0] == args.repo]
    if not repos:
        print("error=no-git-repo")
        return 1
    explicit = args.files or []
    any_failed = False
    for name, path, cfg in repos:
        info = repo_info(name, path, cfg)
        if info.get("error"):
            print(f"[{name}] error={info['error']}")
            any_failed = True
            continue
        files = changed_files(path, info.get("base"), explicit)
        skills, reviewers, triggers = route_for_files(files, path)
        metrics = diff_metrics(path, info.get("base"))
        if metrics["added"] + metrics["deleted"] >= 40 and "ui" not in triggers:
            if "pr-test-analyzer" not in reviewers:
                reviewers.append("pr-test-analyzer")
        if metrics["text"]:
            low = metrics["text"].lower()
            if re.search(r"\b(axios|fetch|http\.request|pg\.query|raw\(|eval\(|innerhtml|upload|webhook|stripe|payment)\b", low):
                if "security-reviewer" not in reviewers:
                    reviewers.append("security-reviewer")
                if "security" not in triggers:
                    triggers.append("security")
            if "catch" in low and "silent-failure-hunter" not in reviewers:
                reviewers.append("silent-failure-hunter")
        print(f"[{name}] files={len(files)} diff={metrics['added']}+/{metrics['deleted']}-")
        if files:
            print("  changed: " + ", ".join(files[:12]) + (" …" if len(files) > 12 else ""))
        print("  skills: " + (" ".join(skills) if skills else "coding-standards"))
        print("  reviewers: " + (" ".join(reviewers) if reviewers else "code-reviewer"))
        print("  triggers: " + (" ".join(triggers) if triggers else "none"))
    return 1 if any_failed else 0


def read_verified(state_path: Path):
    verified = {}
    if not state_path or not state_path.exists():
        return verified
    for line in state_path.read_text(errors="ignore").splitlines():
        m = re.match(r"^\s*VERIFIED_AT\s+([^\s=]+)=([0-9a-fA-F]{7,40})\s*$", line)
        if m:
            verified[m.group(1)] = m.group(2).lower()
    return verified


def cmd_pre_pr(args):
    root = Path(args.root or os.getcwd()).resolve()
    reg = read_json(root / ".claude/repos.json")
    repos = discover_repos(root, reg)
    if args.repo:
        repos = [r for r in repos if r[0] == args.repo]
    if not repos:
        print("error=no-git-repo")
        return 1
    infos = [repo_info(n, p, c) for n, p, c in repos]
    state_path = Path(args.state) if args.state else root / ".claude/runs" / f"{current_state_slug(infos)}.md"
    verified = read_verified(state_path)
    problems = []
    print(f"state={state_path}")
    for info in infos:
        name = info["name"]
        if info.get("error"):
            print(f"repo={name} error={info['error']}")
            problems.append(f"{name}:{info['error']}")
            continue
        path = info["path"]
        base = info.get("base")
        branch = info["branch"]
        head = info["head"]
        clean = info["dirty"] == "no"
        base_drift = "unknown"
        fetch_state = "skip"
        origin_exists = git(path, "remote", "get-url", "origin").returncode == 0
        if origin_exists and base and not args.no_fetch:
            fetch = git(path, "fetch", "--quiet", "origin", base, timeout=30)
            fetch_state = "ok" if fetch.returncode == 0 else "failed"
        base_sha = None
        if base:
            for ref in (f"origin/{base}", f"refs/heads/{base}"):
                res = git(path, "rev-parse", "--verify", "--quiet", ref)
                if res.returncode == 0:
                    base_sha = res.stdout.strip()
                    break
        if base_sha:
            mb = git(path, "merge-base", "HEAD", base_sha)
            if mb.returncode != 0:
                base_drift = "unrelated-history"
            else:
                mb_sha = mb.stdout.strip()
                behind = git(path, "rev-list", "--count", f"HEAD..{base_sha}")
                if behind.returncode == 0 and behind.stdout.strip() == "0":
                    base_drift = "none"
                else:
                    base_files = git(path, "diff", "--name-only", f"{mb_sha}..{base_sha}")
                    head_files = git(path, "diff", "--name-only", f"{mb_sha}..HEAD")
                    bf = {x for x in base_files.stdout.splitlines() if x}
                    hf = {x for x in head_files.stdout.splitlines() if x}
                    overlap = sorted(bf & hf)
                    if overlap:
                        base_drift = "overlap:" + ",".join(overlap[:5])
                    else:
                        base_drift = "disjoint"
        elif not origin_exists:
            base_drift = "no-origin"
        else:
            base_drift = "base-ref-missing"
        verified_sha = verified.get(name)
        if verified_sha:
            verified_match = "yes" if head.lower().startswith(verified_sha) or verified_sha.startswith(head.lower()) else "no"
        else:
            verified_match = "missing"
        print(
            f"repo={name} branch={branch} base={base or '?'} head={head} clean={'yes' if clean else 'no'} "
            f"fetch={fetch_state} base_drift={base_drift} verified={verified_match}"
        )
        if not clean:
            problems.append(f"{name}:dirty")
        if fetch_state == "failed":
            problems.append(f"{name}:fetch-failed")
        if base_drift.startswith("overlap") or base_drift in ("unrelated-history", "base-ref-missing"):
            problems.append(f"{name}:base-drift:{base_drift}")
        if verified_match != "yes":
            problems.append(f"{name}:verified-{verified_match}")
    if problems:
        print("pre_pr=BLOCKED problems=" + ",".join(problems))
        return 1
    print("pre_pr=ok")
    return 0


def main():
    parser = argparse.ArgumentParser(description="Deterministic helpers for the martin workflow")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_context = sub.add_parser("context", help="Print repo topology, branches and heads")
    p_context.add_argument("--root", default=None)
    p_context.add_argument("--repo", default=None)
    p_context.set_defaults(func=cmd_context)

    p_state = sub.add_parser("state", help="Return the ignored run-state path")
    p_state.add_argument("--root", default=None)
    p_state.add_argument("--branch", default=None)
    p_state.set_defaults(func=cmd_state)

    p_route = sub.add_parser("route", help="Map changed/planned files to skills and reviewers")
    p_route.add_argument("--root", default=None)
    p_route.add_argument("--repo", default=None)
    p_route.add_argument("--files", nargs="*", default=[])
    p_route.set_defaults(func=cmd_route)

    p_pre = sub.add_parser("pre-pr", help="Validate clean tree, verified SHA and base drift")
    p_pre.add_argument("--root", default=None)
    p_pre.add_argument("--repo", default=None)
    p_pre.add_argument("--state", default=None)
    p_pre.add_argument("--no-fetch", action="store_true")
    p_pre.set_defaults(func=cmd_pre_pr)

    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
