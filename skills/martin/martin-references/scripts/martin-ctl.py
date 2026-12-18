#!/usr/bin/env python3
"""Deterministic helpers for the martin workflow.

Keep mechanical work out of the model: context, base branch, path routing,
state path, and pre-PR checks (clean tree, verified SHA, base drift).

Usage:
  martin-ctl.py context   [--root DIR] [--repo NAME]
  martin-ctl.py state     [--root DIR] [--branch BRANCH]
  martin-ctl.py pre-work  --state FILE [--root DIR] [--no-fetch]
  martin-ctl.py verify    --state FILE [--root DIR] [--repo NAME] [--coverage]
  martin-ctl.py certify   --state FILE [--root DIR]
  martin-ctl.py route     [--root DIR] [--repo NAME] [--files FILE ... | --diff]
  martin-ctl.py pre-pr    --state FILE [--root DIR] [--repo NAME] [--no-fetch]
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


def parse_state(state_path):
    """Read the small machine-readable fields from the markdown run state."""
    data = {
        "tier": None,
        "target_branch": None,
        "repos": {},
        "code_verified": {},
        "verified": {},
        "pushed_sha": {},
        "pr_url": {},
    }
    if not state_path or not Path(state_path).exists():
        return data
    for line in Path(state_path).read_text(errors="ignore").splitlines():
        s = line.strip()
        m = re.match(r"^tier:\s*(lite|standard|high-risk)\b", s, re.I)
        if m:
            data["tier"] = m.group(1).lower()
            continue
        m = re.match(r"^(?:target_branch|branch):\s*(\S+)", s)
        if m:
            data["target_branch"] = m.group(1)
            continue
        m = re.match(r"^repo:\s+(\S+)\s+base=(\S+)\s+initial=([0-9a-fA-F]{7,40})\b", s)
        if m:
            data["repos"][m.group(1)] = {"base": m.group(2), "initial": m.group(3).lower()}
            continue
        # Backward-compatible one-line form: repos: api=main@abc1234
        m = re.match(r"^repos:\s*(.+)$", s)
        if m:
            for item in re.split(r"[,\s]+", m.group(1).strip()):
                mm = re.match(r"^([^=]+)=([^@]+)@([0-9a-fA-F]{7,40})$", item)
                if mm:
                    data["repos"][mm.group(1)] = {"base": mm.group(2), "initial": mm.group(3).lower()}
            continue
        m = re.match(r"^CODE_VERIFIED_AT\s+([^\s=]+)=([0-9a-fA-F]{7,40})\s*$", s)
        if m:
            data["code_verified"][m.group(1)] = m.group(2).lower()
            continue
        m = re.match(r"^VERIFIED_AT\s+([^\s=]+)=([0-9a-fA-F]{7,40})\s*$", s)
        if m:
            data["verified"][m.group(1)] = m.group(2).lower()
            continue
        m = re.match(r"^pushed_sha\s+([^\s=]+)=([0-9a-fA-F]{7,40})\s*$", s)
        if m:
            data["pushed_sha"][m.group(1)] = m.group(2).lower()
            continue
        m = re.match(r"^pr_url\s+([^\s=]+)=(\S+)\s*$", s)
        if m:
            data["pr_url"][m.group(1)] = m.group(2)
            continue
    return data


def rewrite_state_lines(state_path, remove_prefixes, append_lines):
    path = Path(state_path)
    text = path.read_text(errors="ignore") if path.exists() else ""
    lines = text.splitlines()
    kept = []
    for line in lines:
        s = line.strip()
        if any(s.startswith(prefix) for prefix in remove_prefixes):
            continue
        kept.append(line)
    while kept and kept[-1] == "":
        kept.pop()
    if kept:
        kept.append("")
    kept.extend(append_lines)
    path.write_text("\n".join(kept) + "\n")


def is_docs_path(path):
    p = path.replace(os.sep, "/")
    return p.endswith(".md") or p.startswith("docs/")


def is_sensitive_path(path):
    p = path.replace(os.sep, "/").lower()
    return bool(
        re.search(
            r"(^|/)(auth|authn|authz|security|payments?|billing|stripe|secrets?|migrations?|schema|sessions?|permissions?|rbac)(/|\.|_|-)|(^|/)(auth|session|token|password|oauth|rbac|permission|role|secret|security)[^/]*\.(ts|tsx|js|jsx|py|go|java|rb|php|cs)$|\.sql$",
            p,
        )
    )


def resolve_repo_paths(root, registry, state):
    repos = discover_repos(root, registry)
    by_name = {name: (path, cfg) for name, path, cfg in repos}
    if state and state.get("repos"):
        out = []
        for n, scfg in state["repos"].items():
            if n in by_name:
                path, rcfg = by_name[n]
                out.append((n, path, registry_merge(rcfg, scfg)))
            elif len(repos) == 1 and not registry:
                path, rcfg = repos[0]
                out.append((n, path, registry_merge(rcfg, scfg)))
            else:
                out.append((n, Path(root) / n, dict(scfg)))
        return out
    return [(name, path, cfg) for name, (path, cfg) in by_name.items()]


def registry_merge(cfg, state_repo):
    merged = dict(cfg or {})
    if state_repo.get("base"):
        merged["base"] = state_repo["base"]
    return merged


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


def git_full(repo, rev):
    res = git(repo, "rev-parse", "--verify", "--quiet", f"{rev}^{{commit}}")
    return res.stdout.strip() if res.returncode == 0 else None


def short(repo, rev):
    res = git(repo, "rev-parse", "--short=12", rev)
    return res.stdout.strip() if res.returncode == 0 else rev


def docs_only(repo, base_sha, head_sha):
    res = git(repo, "diff", "--name-only", f"{base_sha}..{head_sha}")
    if res.returncode != 0:
        return False, []
    files = [x for x in res.stdout.splitlines() if x]
    return all(is_docs_path(f) for f in files), files


def cmd_pre_work(args):
    root = Path(args.root or os.getcwd()).resolve()
    state_path = Path(args.state)
    state = parse_state(state_path)
    if not state_path.exists():
        print(f"error=state-missing path={state_path}")
        return 1
    target = state.get("target_branch")
    if not target:
        print("error=target_branch-missing")
        return 1
    reg = read_json(root / ".claude/repos.json")
    entries = resolve_repo_paths(root, reg, state)
    if not entries:
        print("error=no-repo")
        return 1
    prepared = []
    for name, path, cfg in entries:
        info = repo_info(name, path, cfg)
        if info.get("error"):
            print(f"repo={name} error={info['error']}")
            return 1
        if info["dirty"] != "no":
            print(f"repo={name} blocked=dirty-tree")
            return 1
        base = cfg.get("base") or state.get("repos", {}).get(name, {}).get("base")
        if not base:
            print(f"repo={name} blocked=base-missing")
            return 1
        if not args.no_fetch and git(path, "remote", "get-url", "origin").returncode == 0:
            fetch = git(path, "fetch", "--quiet", "origin", base, timeout=30)
            if fetch.returncode != 0:
                print(f"repo={name} blocked=fetch-failed base={base}")
                return 1
        base_ref = f"origin/{base}" if git(path, "rev-parse", "--verify", "--quiet", f"origin/{base}").returncode == 0 else base
        if git(path, "rev-parse", "--verify", "--quiet", base_ref).returncode != 0:
            print(f"repo={name} blocked=base-ref-missing base={base}")
            return 1
        prepared.append((name, path, base, base_ref))
    for name, path, base, base_ref in prepared:
        exists = git(path, "rev-parse", "--verify", "--quiet", f"refs/heads/{target}").returncode == 0
        if exists:
            res = git(path, "checkout", "--quiet", target)
        else:
            res = git(path, "checkout", "--quiet", "-b", target, base_ref)
        if res.returncode != 0:
            print(f"repo={name} blocked=checkout-failed target={target}")
            return 1
        head = short(path, "HEAD")
        print(f"repo={name} branch={target} base={base} head={head} status=ready")
    print(f"pre_work=ready state={state_path}")
    return 0


def run_shell(cmd, cwd, log_path, timeout=900):
    import subprocess as _sp
    try:
        with open(log_path, "w") as log:
            proc = _sp.run(cmd, shell=True, cwd=str(cwd), stdout=log, stderr=_sp.STDOUT, text=True, timeout=timeout)
        return proc.returncode
    except _sp.TimeoutExpired:
        return 124
    except OSError as exc:
        Path(log_path).write_text(str(exc) + "\n")
        return 127


def ansi(text):
    return re.sub(r"\x1b\[[0-9;]*m", "", text)


def cmd_verify(args):
    import tempfile
    root = Path(args.root or os.getcwd()).resolve()
    state_path = Path(args.state)
    if not state_path.exists():
        print(f"error=state-missing path={state_path}")
        return 1
    state = parse_state(state_path)
    tier = state.get("tier")
    if tier not in ("lite", "standard", "high-risk"):
        print("error=tier-missing-or-invalid")
        return 1
    reg = read_json(root / ".claude/repos.json")
    entries = resolve_repo_paths(root, reg, state)
    if args.repo:
        entries = [e for e in entries if e[0] == args.repo]
    if not entries:
        print("error=no-repo")
        return 1
    slug = current_state_slug([{"branch": state.get("target_branch") or "run"}])
    results = []
    ok = True
    for name, path, cfg in entries:
        info = repo_info(name, path, cfg)
        if info.get("error"):
            print(f"repo={name} error={info['error']}")
            ok = False
            continue
        if info["dirty"] != "no":
            print(f"repo={name} error=dirty-tree")
            ok = False
            continue
        sha = short(path, "HEAD")
        logdir = Path(tempfile.gettempdir()) / "martin-verify" / slug / name
        logdir.mkdir(parents=True, exist_ok=True)
        gates = dict(cfg.get("verify") or {})
        if not any(gates.values()) and (path / "package.json").exists():
            try:
                pkg = json.loads((path / "package.json").read_text())
                scripts = pkg.get("scripts") or {}
                for g in ("build", "test", "lint"):
                    if g in scripts:
                        gates[g] = f"npm run {g}"
            except Exception:
                pass
        if args.coverage and cfg.get("coverage"):
            gates["coverage"] = cfg["coverage"]
        statuses = []
        repo_ok = True
        if isinstance(gates, dict) and any(gates.values()):
            print(f"repo={name} sha={sha} tier={tier}")
            for gate, cmd in gates.items():
                if not cmd:
                    print(f"  SKIP {gate} (no command)")
                    statuses.append(f"{gate}:SKIP")
                    continue
                log_path = logdir / f"{gate}.log"
                print(f"  RUN {gate} -> {cmd}")
                rc = run_shell(str(cmd), path, log_path)
                if rc == 0:
                    print(f"  PASS {gate} log={log_path}")
                    statuses.append(f"{gate}:PASS")
                else:
                    print(f"  FAIL {gate} log={log_path}")
                    lines = Path(log_path).read_text(errors="ignore").splitlines()[-15:]
                    for line in lines:
                        print("    " + line)
                    statuses.append(f"{gate}:FAIL")
                    repo_ok = False
                    break
                if git(path, "status", "--porcelain").stdout.strip():
                    print(f"  TREE_MUTATED after {gate}")
                    statuses.append(f"{gate}:TREE_MUTATED")
                    repo_ok = False
                    break
            if repo_ok and all(v in ("SKIP", "NOT_APPLICABLE") for v in [x.split(":", 1)[1] for x in statuses]):
                print("  NO_GATES ran")
                statuses.append("NO_GATES:NOT_RUN")
                repo_ok = False
        elif (root / ".claude/verify.sh").exists():
            log_path = logdir / "verify-sh.log"
            print(f"repo={name} sha={sha} tier={tier} -> verify.sh")
            rc = run_shell(f"bash .claude/verify.sh {name}", root, log_path)
            out = ansi(Path(log_path).read_text(errors="ignore"))
            for line in out.splitlines():
                m = re.match(r"^\s*(PASS|FAIL|SKIP)\s+(\S+)", line)
                if m:
                    statuses.append(f"{m.group(2)}:{'NOT_APPLICABLE' if m.group(1) == 'SKIP' else m.group(1)}")
            if rc == 0:
                print(f"  PASS verify.sh logs={logdir}")
                if not statuses:
                    statuses.append("verify.sh:PASS")
            else:
                print(f"  FAIL verify.sh log={log_path}")
                for line in out.splitlines()[-15:]:
                    print("    " + line)
                repo_ok = False
                if not statuses:
                    statuses.append("verify.sh:FAIL")
            if repo_ok and git(path, "status", "--porcelain").stdout.strip():
                print("  TREE_MUTATED")
                statuses.append("tree:MUTATED")
                repo_ok = False
        else:
            print(f"repo={name} error=no-gates-config (add .claude/repos.json or .claude/verify.sh)")
            repo_ok = False
        results.append((name, path, sha, repo_ok, statuses, logdir))
        if not repo_ok:
            ok = False
    if not ok:
        print("verify=FAIL")
        return 1
    remove_prefixes = []
    append = []
    for name, path, sha, repo_ok, statuses, logdir in results:
        remove_prefixes += [f"CODE_VERIFIED_AT {name}=", f"VERIFIED_AT {name}=", f"VERIFY {name} "]
        append.append(f"CODE_VERIFIED_AT {name}={sha}")
        append.append(f"VERIFIED_AT {name}={sha}")
        append.append(f"VERIFY {name} tier={tier} gates={','.join(statuses)} log={logdir} status=PASS")
    rewrite_state_lines(state_path, remove_prefixes, append)
    print(f"verify=PASS state={state_path}")
    return 0


def cmd_certify(args):
    root = Path(args.root or os.getcwd()).resolve()
    state_path = Path(args.state)
    if not state_path.exists():
        print(f"error=state-missing path={state_path}")
        return 1
    state = parse_state(state_path)
    reg = read_json(root / ".claude/repos.json")
    entries = resolve_repo_paths(root, reg, state)
    if not entries:
        print("error=no-repo")
        return 1
    updates = []
    docs_only_any = False
    for name, path, cfg in entries:
        info = repo_info(name, path, cfg)
        if info.get("error") or info["dirty"] != "no":
            print(f"repo={name} error=dirty-or-missing")
            return 1
        head_full = git_full(path, "HEAD")
        head_short = short(path, "HEAD")
        code_sha = state.get("code_verified", {}).get(name)
        if not code_sha:
            print(f"repo={name} error=CODE_VERIFIED_AT-missing (run verify first)")
            return 1
        code_full = git_full(path, code_sha)
        if not code_full:
            print(f"repo={name} error=CODE_VERIFIED_AT-unknown sha={code_sha}")
            return 1
        if code_full == head_full:
            updates.append(f"VERIFIED_AT {name}={head_short}")
            print(f"repo={name} head={head_short} docs_only=no status=certified")
            continue
        anc = git(path, "merge-base", "--is-ancestor", code_full, head_full)
        if anc.returncode != 0:
            print(f"repo={name} error=HEAD-not-descendant-of-CODE_VERIFIED_AT")
            return 1
        good, files = docs_only(path, code_full, head_full)
        if not good:
            print(f"repo={name} error=non-docs-changed-since-CODE_VERIFIED_AT files={','.join(files[:8])}")
            return 1
        updates.append(f"VERIFIED_AT {name}={head_short}")
        docs_only_any = True
        print(f"repo={name} head={head_short} docs_only=yes files={len(files)} status=certified")
    rewrite_state_lines(state_path, ["VERIFIED_AT "], updates)
    print("certify=PASS" + (" docs_only=yes" if docs_only_any else ""))
    return 0


def state_line_count(state_path):
    try:
        return len(Path(state_path).read_text(errors="ignore").splitlines())
    except Exception:
        return 0


def cmd_pre_pr(args):
    root = Path(args.root or os.getcwd()).resolve()
    state_path = Path(args.state) if args.state else None
    if not state_path or not state_path.exists():
        print(f"error=state-missing path={state_path}")
        return 1
    state = parse_state(state_path)
    reg = read_json(root / ".claude/repos.json")
    entries = resolve_repo_paths(root, reg, state)
    if args.repo:
        entries = [e for e in entries if e[0] == args.repo]
    if not entries:
        print("error=no-git-repo")
        return 1
    tier = state.get("tier")
    problems = []
    state_lines = state_line_count(state_path)
    print(f"state={state_path} lines={state_lines}")
    if state_lines > 100:
        problems.append(f"state-too-large:{state_lines}")
    for name, path, cfg in entries:
        info = repo_info(name, path, cfg)
        if info.get("error"):
            print(f"repo={name} error={info['error']}")
            problems.append(f"{name}:{info['error']}")
            continue
        base = cfg.get("base") or info.get("base")
        branch = info["branch"]
        head_short = info["head"]
        head_full = git_full(path, "HEAD")
        clean = info["dirty"] == "no"
        # code vs final certification
        code_sha = state.get("code_verified", {}).get(name)
        verified_sha = state.get("verified", {}).get(name)
        cert_status = "ok"
        docs_only_files = []
        if not code_sha:
            cert_status = "missing-code-verified"
        elif not verified_sha:
            cert_status = "missing-verified"
        else:
            verified_full = git_full(path, verified_sha)
            code_full = git_full(path, code_sha)
            if not verified_full or not code_full:
                cert_status = "unknown-sha"
            elif verified_full != head_full:
                cert_status = "verified-sha-mismatch"
            elif verified_full != code_full:
                ok_docs, files = docs_only(path, code_full, verified_full)
                if ok_docs:
                    cert_status = "docs-only"
                    docs_only_files = files
                else:
                    cert_status = "code-changed-after-verify"
        # tier coherence
        changed = changed_files(path, base, None)
        metrics = diff_metrics(path, base)
        sensitive = [f for f in changed if is_sensitive_path(f)]
        tier_status = "ok"
        if tier not in ("lite", "standard", "high-risk"):
            tier_status = "missing-invalid"
        elif tier != "high-risk" and sensitive:
            tier_status = "mismatch-sensitive"
        elif tier == "lite" and (len(changed) > 5 or metrics["added"] + metrics["deleted"] > 30):
            tier_status = "mismatch-scope"
        # base drift: actual mergeability, not just file overlap
        base_drift = "unknown"
        base_warning = ""
        fetch_state = "skip"
        origin_exists = git(path, "remote", "get-url", "origin").returncode == 0
        if origin_exists and base and not args.no_fetch:
            fetch = git(path, "fetch", "--quiet", "origin", base, timeout=30)
            fetch_state = "ok" if fetch.returncode == 0 else "failed"
        base_full = None
        if base:
            for ref in (f"origin/{base}", f"refs/heads/{base}"):
                res = git(path, "rev-parse", "--verify", "--quiet", ref)
                if res.returncode == 0:
                    base_full = res.stdout.strip()
                    break
        if base_full:
            mb = git(path, "merge-base", "HEAD", base_full)
            if mb.returncode != 0:
                base_drift = "unrelated-history"
            else:
                mb_sha = mb.stdout.strip()
                behind = git(path, "rev-list", "--count", f"HEAD..{base_full}")
                if behind.returncode == 0 and behind.stdout.strip() == "0":
                    base_drift = "none"
                else:
                    mt = git(path, "merge-tree", "--write-tree", "HEAD", base_full)
                    if mt.returncode == 0:
                        base_drift = "mergeable"
                        base_files = git(path, "diff", "--name-only", f"{mb_sha}..{base_full}")
                        shared = re.compile(r"(^|/)(package-lock\\.json|npm-shrinkwrap\\.json|pnpm-lock\\.yaml|yarn\\.lock|types?/|dto/|schema|migrations?/|openapi|swagger|proto)(/|\\.|$)|lock", re.I)
                        hits = [x for x in base_files.stdout.splitlines() if x and shared.search(x)]
                        if hits:
                            base_warning = "shared:" + ",".join(hits[:5])
                    elif mt.returncode == 1:
                        base_drift = "conflict"
                    else:
                        # Older git without merge-tree --write-tree: conservative overlap fallback.
                        base_files = git(path, "diff", "--name-only", f"{mb_sha}..{base_full}")
                        head_files = git(path, "diff", "--name-only", f"{mb_sha}..HEAD")
                        overlap = sorted(set(base_files.stdout.splitlines()) & set(head_files.stdout.splitlines()))
                        base_drift = "conflict:" + ",".join(overlap[:5]) if overlap else "mergeable"
        elif not origin_exists:
            base_drift = "no-origin"
        else:
            base_drift = "base-ref-missing"
        print(
            f"repo={name} branch={branch} base={base or '?'} head={head_short} clean={'yes' if clean else 'no'} "
            f"tier={tier or '?'}({tier_status}) files={len(changed)} diff={metrics['added']}+/{metrics['deleted']}- "
            f"fetch={fetch_state} base_drift={base_drift} cert={cert_status} verified={verified_sha or 'missing'} code={code_sha or 'missing'}"
        )
        if docs_only_files:
            print(f"  docs_only={','.join(docs_only_files[:8])}")
        if base_warning:
            print(f"  base_warning={base_warning}")
        if not clean:
            problems.append(f"{name}:dirty")
        if fetch_state == "failed":
            problems.append(f"{name}:fetch-failed")
        if cert_status not in ("ok", "docs-only"):
            problems.append(f"{name}:{cert_status}")
        if tier_status != "ok":
            problems.append(f"{name}:tier-{tier_status}")
        if base_drift.startswith("conflict") or base_drift in ("unrelated-history", "base-ref-missing"):
            problems.append(f"{name}:base-drift-{base_drift}")
        if base_drift == "no-origin":
            print(f"  note=no-origin (cannot verify remote base drift)")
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

    p_prework = sub.add_parser("pre-work", help="Validate state and create/checkout target branch from base")
    p_prework.add_argument("--state", required=True)
    p_prework.add_argument("--root", default=None)
    p_prework.add_argument("--no-fetch", action="store_true")
    p_prework.set_defaults(func=cmd_pre_work)

    p_verify = sub.add_parser("verify", help="Run registry gates, check tree mutation and write CODE_VERIFIED_AT/VERIFIED_AT")
    p_verify.add_argument("--state", required=True)
    p_verify.add_argument("--root", default=None)
    p_verify.add_argument("--repo", default=None)
    p_verify.add_argument("--coverage", action="store_true")
    p_verify.set_defaults(func=cmd_verify)

    p_certify = sub.add_parser("certify", help="Advance VERIFIED_AT after docs-only commits (or same HEAD)")
    p_certify.add_argument("--state", required=True)
    p_certify.add_argument("--root", default=None)
    p_certify.set_defaults(func=cmd_certify)

    p_route = sub.add_parser("route", help="Map changed/planned files to skills and reviewers")
    p_route.add_argument("--root", default=None)
    p_route.add_argument("--repo", default=None)
    p_route.add_argument("--files", nargs="*", default=[])
    p_route.add_argument("--diff", action="store_true", help="Use the actual git diff (verify stage)")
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
