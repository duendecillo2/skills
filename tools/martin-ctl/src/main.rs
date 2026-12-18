use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[allow(dead_code)]
#[derive(Clone, Debug)]
struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_obj(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(o) => Some(o),
            _ => None,
        }
    }
}

fn json_get<'a>(obj: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn parse(text: &'a str) -> Option<Json> {
        let mut p = JsonParser { bytes: text.as_bytes(), pos: 0 };
        let v = p.value()?;
        p.ws();
        if p.pos == p.bytes.len() { Some(v) } else { None }
    }
    fn ws(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' '|b'\n'|b'\r'|b'\t') {
            self.pos += 1;
        }
    }
    fn value(&mut self) -> Option<Json> {
        self.ws();
        let b = *self.bytes.get(self.pos)?;
        match b {
            b'{' => self.object(),
            b'[' => self.array(),
            b'"' => self.string().map(Json::Str),
            b't' => { self.literal("true")?; Some(Json::Bool(true)) }
            b'f' => { self.literal("false")?; Some(Json::Bool(false)) }
            b'n' => { self.literal("null")?; Some(Json::Null) }
            b'-'|b'0'..=b'9' => self.number(),
            _ => None,
        }
    }
    fn literal(&mut self, lit: &str) -> Option<()> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Some(())
        } else { None }
    }
    fn string(&mut self) -> Option<String> {
        if *self.bytes.get(self.pos)? != b'"' { return None; }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Some(out),
                b'\\' => {
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.bytes.get(self.pos..self.pos+4)?).ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            self.pos += 4;
                            if let Some(ch) = char::from_u32(code) { out.push(ch); }
                        }
                        _ => return None,
                    }
                }
                _ => {
                    let start = self.pos - 1;
                    if b < 0x80 {
                        out.push(b as char);
                    } else {
                        // copy one UTF-8 sequence (find length)
                        let len = if b & 0xE0 == 0xC0 { 2 } else if b & 0xF0 == 0xE0 { 3 } else { 4 };
                        let end = start + len;
                        out.push_str(std::str::from_utf8(self.bytes.get(start..end)?).ok()?);
                        self.pos = end;
                    }
                }
            }
        }
        None
    }
    fn number(&mut self) -> Option<Json> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') { self.pos += 1; }
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b'0'..=b'9'|b'.'|b'e'|b'E'|b'+'|b'-') {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        s.parse::<f64>().ok().map(Json::Num)
    }
    fn array(&mut self) -> Option<Json> {
        self.pos += 1;
        let mut out = Vec::new();
        self.ws();
        if self.bytes.get(self.pos) == Some(&b']') { self.pos += 1; return Some(Json::Arr(out)); }
        loop {
            out.push(self.value()?);
            self.ws();
            match self.bytes.get(self.pos) {
                Some(b',') => { self.pos += 1; self.ws(); }
                Some(b']') => { self.pos += 1; return Some(Json::Arr(out)); }
                _ => return None,
            }
        }
    }
    fn object(&mut self) -> Option<Json> {
        self.pos += 1;
        let mut out = Vec::new();
        self.ws();
        if self.bytes.get(self.pos) == Some(&b'}') { self.pos += 1; return Some(Json::Obj(out)); }
        loop {
            self.ws();
            let key = self.string()?;
            self.ws();
            if self.bytes.get(self.pos) != Some(&b':') { return None; }
            self.pos += 1;
            let val = self.value()?;
            out.push((key, val));
            self.ws();
            match self.bytes.get(self.pos) {
                Some(b',') => { self.pos += 1; }
                Some(b'}') => { self.pos += 1; return Some(Json::Obj(out)); }
                _ => return None,
            }
        }
    }
}


fn run_capture(mut cmd: Command, timeout: Duration) -> Out {
    let spawned = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            return Out {
                code: 127,
                stdout: String::new(),
                stderr: e.to_string(),
            }
        }
    };
    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();
    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = stdout_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = stderr_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(15));
            }
            Err(_) => break None,
        }
    };
    let out_buf = out_thread.join().unwrap_or_default();
    let err_buf = err_thread.join().unwrap_or_default();
    let code = status.and_then(|s| s.code()).unwrap_or(124);
    Out {
        code,
        stdout: String::from_utf8_lossy(&out_buf).into_owned(),
        stderr: String::from_utf8_lossy(&err_buf).into_owned(),
    }
}

fn git(repo: &Path, args: &[&str], timeout_secs: u64) -> Out {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    run_capture(cmd, Duration::from_secs(timeout_secs))
}

fn run_shell_log(cmd: &str, cwd: &Path, log_path: &Path, timeout_secs: u64) -> i32 {
    let log = match File::create(log_path) {
        Ok(f) => f,
        Err(_) => return 127,
    };
    let log2 = match log.try_clone() {
        Ok(f) => f,
        Err(_) => return 127,
    };
    let mut command = if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.args(["/C", cmd]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", cmd]);
        c
    };
    command
        .current_dir(cwd)
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log2));
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = fs::write(log_path, format!("{e}\n"));
            return 127;
        }
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code().unwrap_or(1),
            Ok(None) => {
                if start.elapsed() >= Duration::from_secs(timeout_secs) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return 124;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = child.kill();
                return 1;
            }
        }
    }
}

fn read_json_objects(path: &Path) -> Vec<(String, Json)> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let value = match JsonParser::parse(&text) {
        Some(v) => v,
        None => return Vec::new(),
    };
    let obj = match value {
        Json::Obj(obj) => obj,
        _ => return Vec::new(),
    };
    obj.into_iter()
        .filter(|(k, v)| !k.starts_with('_') && matches!(v, Json::Obj(_)))
        .collect()
}

fn abs_root(root: Option<&str>) -> PathBuf {
    let raw = match root {
        Some(r) => PathBuf::from(r),
        None => env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    fs::canonicalize(&raw).unwrap_or(raw)
}

#[allow(dead_code)]
#[derive(Clone, Default)]
struct RepoState {
    base: String,
    initial: String,
}

#[derive(Default)]
struct State {
    tier: Option<String>,
    target_branch: Option<String>,
    repos: Vec<(String, RepoState)>,
    code_verified: BTreeMap<String, String>,
    verified: BTreeMap<String, String>,
    #[allow(dead_code)]
    pushed_sha: BTreeMap<String, String>,
    #[allow(dead_code)]
    pr_url: BTreeMap<String, String>,
}

impl State {
    fn repo_base(&self, name: &str) -> Option<&str> {
        self.repos
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| r.base.as_str())
    }
}

fn is_hex_sha(s: &str) -> bool {
    let len = s.len();
    (7..=40).contains(&len) && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn parse_key_sha(s: &str, key: &str) -> Option<(String, String)> {
    if !s.starts_with(key) {
        return None;
    }
    let rest = s[key.len()..].trim();
    if !rest.contains('=') {
        return None;
    }
    let mut parts = rest.splitn(2, '=');
    let name = parts.next()?.trim();
    let value = parts.next()?.trim();
    if name.is_empty() || !is_hex_sha(value) {
        return None;
    }
    Some((name.to_string(), value.to_lowercase()))
}

fn parse_state(state_path: &Path) -> State {
    let mut state = State::default();
    if !state_path.exists() {
        return state;
    }
    let text = fs::read_to_string(state_path).unwrap_or_default();
    for line in text.lines() {
        let s = line.trim();
        if let Some(rest) = s.strip_prefix("tier:") {
            let t = rest.trim().to_lowercase();
            if ["lite", "standard", "high-risk"].contains(&t.as_str()) {
                state.tier = Some(t);
                continue;
            }
        }
        for prefix in ["target_branch:", "branch:"] {
            if let Some(rest) = s.strip_prefix(prefix) {
                if let Some(first) = rest.split_whitespace().next() {
                    state.target_branch = Some(first.to_string());
                    continue;
                }
            }
        }
        if let Some(rest) = s.strip_prefix("repo:") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() >= 3 {
                let name = parts[0];
                let base = parts[1].strip_prefix("base=");
                let initial = parts[2].strip_prefix("initial=");
                if let (Some(base), Some(initial)) = (base, initial) {
                    if !base.is_empty() && is_hex_sha(initial) {
                        state.repos.push((
                            name.to_string(),
                            RepoState {
                                base: base.to_string(),
                                initial: initial.to_lowercase(),
                            },
                        ));
                        continue;
                    }
                }
            }
        }
        if let Some(rest) = s.strip_prefix("repos:") {
            for item in rest.trim().split(|c: char| c == ',' || c.is_whitespace()) {
                if item.is_empty() {
                    continue;
                }
                if let Some(eq) = item.find('=') {
                    let name = &item[..eq];
                    let val = &item[eq + 1..];
                    if let Some(at) = val.rfind('@') {
                        let base = &val[..at];
                        let initial = &val[at + 1..];
                        if !name.is_empty() && !base.is_empty() && is_hex_sha(initial) {
                            state.repos.push((
                                name.to_string(),
                                RepoState {
                                    base: base.to_string(),
                                    initial: initial.to_lowercase(),
                                },
                            ));
                        }
                    }
                }
            }
            continue;
        }
        if let Some((name, sha)) = parse_key_sha(s, "CODE_VERIFIED_AT") {
            state.code_verified.insert(name, sha);
            continue;
        }
        if let Some((name, sha)) = parse_key_sha(s, "VERIFIED_AT") {
            state.verified.insert(name, sha);
            continue;
        }
        if let Some((name, sha)) = parse_key_sha(s, "pushed_sha") {
            state.pushed_sha.insert(name, sha);
            continue;
        }
        if let Some(rest) = s.strip_prefix("pr_url") {
            let rest = rest.trim();
            if let Some((name, url)) = rest.split_once('=') {
                if !name.is_empty() && !url.is_empty() {
                    state.pr_url.insert(name.to_string(), url.to_string());
                }
            }
            continue;
        }
    }
    state
}

fn rewrite_state_lines(state_path: &Path, remove_prefixes: &[String], append: &[String]) {
    let text = fs::read_to_string(state_path).unwrap_or_default();
    let mut kept: Vec<String> = text
        .lines()
        .filter(|line| {
            let s = line.trim();
            !remove_prefixes.iter().any(|p| s.starts_with(p))
        })
        .map(String::from)
        .collect();
    while kept.last().map(|s| s.is_empty()).unwrap_or(false) {
        kept.pop();
    }
    if !kept.is_empty() {
        kept.push(String::new());
    }
    kept.extend(append.iter().cloned());
    let out = format!("{}\n", kept.join("\n"));
    let _ = fs::write(state_path, out);
}

fn is_docs_path(path: &str) -> bool {
    let p = path.replace('\\', "/");
    p.ends_with(".md") || p.starts_with("docs/")
}

fn is_sensitive_path(path: &str) -> bool {
    let p = path.replace('\\', "/").to_lowercase();
    if p.ends_with(".sql") {
        return true;
    }
    let names = [
        "auth", "authn", "authz", "security", "payment", "payments", "billing", "stripe",
        "secret", "secrets", "migration", "migrations", "schema", "session", "sessions",
        "permission", "permissions", "rbac",
    ];
    for component in p.split(|c: char| c == '/' || c == '\\' || c == '_' || c == '-' || c == '.') {
        if component.is_empty() {
            continue;
        }
        if names.contains(&component) || component.starts_with("auth") {
            return true;
        }
        for ext in ["ts", "tsx", "js", "jsx", "py", "go", "java", "rb", "php", "cs"] {
            if component.starts_with("auth") && p.ends_with(&format!(".{ext}")) {
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Default)]
struct RepoCfg {
    slug: Option<String>,
    base: Option<String>,
    verify: Vec<(String, Option<String>)>,
    coverage: Option<String>,
}

fn cfg_from_value(v: &Json) -> RepoCfg {
    let mut cfg = RepoCfg::default();
    let obj = match v.as_obj() {
        Some(o) => o,
        None => return cfg,
    };
    cfg.slug = json_get(obj, "slug").and_then(|v| v.as_str()).map(String::from);
    cfg.base = json_get(obj, "base").and_then(|v| v.as_str()).map(String::from);
    cfg.coverage = json_get(obj, "coverage").and_then(|v| v.as_str()).map(String::from);
    if let Some(Json::Obj(gates)) = json_get(obj, "verify") {
        for (k, v) in gates {
            let val = v.as_str().map(String::from);
            cfg.verify.push((k.clone(), val));
        }
    }
    cfg
}

fn read_registry(root: &Path) -> Vec<(String, RepoCfg)> {
    read_json_objects(&root.join(".claude/repos.json"))
        .into_iter()
        .map(|(k, v)| (k, cfg_from_value(&v)))
        .collect()
}

fn cfg_with_base(cfg: Option<&RepoCfg>, base: Option<&str>) -> RepoCfg {
    let mut out = cfg.cloned().unwrap_or_default();
    if let Some(b) = base {
        out.base = Some(b.to_string());
    }
    out
}

fn slug_from_repo(repo: &Path) -> String {
    let res = git(repo, &["remote", "get-url", "origin"], 20);
    if res.code == 0 {
        let url = res.stdout.trim().trim_end_matches(".git");
        let normalized = url.replace(':', "/");
        let parts: Vec<&str> = normalized
            .split(|c: char| c == '/' || c == '\\')
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() >= 2 {
            return format!("{}/{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        }
        if let Some(last) = parts.last() {
            return (*last).to_string();
        }
    }
    repo.file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("repo")
        .to_string()
}

fn repo_default_branch(_repo: &Path, slug: &str) -> Option<String> {
    if slug.is_empty() {
        return None;
    }
    let mut cmd = Command::new("gh");
    cmd.args([
        "repo",
        "view",
        slug,
        "--json",
        "defaultBranchRef",
        "--jq",
        ".defaultBranchRef.name",
    ]);
    let res = run_capture(cmd, Duration::from_secs(10));
    if res.code != 0 {
        return None;
    }
    let value = res.stdout.trim();
    if value.is_empty() || value == "null" {
        None
    } else {
        Some(value.to_string())
    }
}

fn discover_repos(root: &Path, registry: &[(String, RepoCfg)]) -> Vec<(String, PathBuf, RepoCfg)> {
    let mut out = Vec::new();
    if !registry.is_empty() {
        for (name, cfg) in registry {
            out.push((name.clone(), root.join(name), cfg.clone()));
        }
        if out.len() == 1 && !out[0].1.exists() {
            if git(root, &["rev-parse", "--is-inside-work-tree"], 20).code == 0 {
                out[0].1 = root.to_path_buf();
            }
        }
        return out;
    }
    if git(root, &["rev-parse", "--is-inside-work-tree"], 20).code == 0 {
        let label = root
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("repo")
            .to_string();
        out.push((label, root.to_path_buf(), RepoCfg::default()));
    }
    out
}

#[allow(dead_code)]
#[derive(Clone)]
struct RepoInfo {
    name: String,
    path: PathBuf,
    slug: String,
    base: Option<String>,
    base_source: String,
    branch: String,
    head: String,
    dirty: bool,
    error: Option<String>,
}

fn repo_info(name: &str, path: &Path, cfg: &RepoCfg) -> RepoInfo {
    let fail = |err: &str| RepoInfo {
        name: name.to_string(),
        path: path.to_path_buf(),
        slug: String::new(),
        base: None,
        base_source: String::new(),
        branch: String::new(),
        head: String::new(),
        dirty: false,
        error: Some(err.to_string()),
    };
    if !path.exists() {
        return fail("missing-dir");
    }
    if git(path, &["rev-parse", "--is-inside-work-tree"], 20).code != 0 {
        return fail("not-a-git-repo");
    }
    let slug = cfg
        .slug
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| slug_from_repo(path));
    let mut base = cfg.base.clone();
    let mut source = if base.is_some() { "registry" } else { "missing" }.to_string();
    if base.is_none() {
        if let Some(b) = repo_default_branch(path, &slug) {
            base = Some(b);
            source = "repo-default".to_string();
        }
    }
    let br = git(path, &["rev-parse", "--abbrev-ref", "HEAD"], 20);
    let branch = if br.code == 0 {
        br.stdout.trim().to_string()
    } else {
        "?".to_string()
    };
    let hd = git(path, &["rev-parse", "--short=12", "HEAD"], 20);
    let head = if hd.code == 0 {
        hd.stdout.trim().to_string()
    } else {
        "?".to_string()
    };
    let st = git(path, &["status", "--porcelain"], 20);
    let dirty = st.code != 0 || !st.stdout.trim().is_empty();
    RepoInfo {
        name: name.to_string(),
        path: path.to_path_buf(),
        slug,
        base,
        base_source: source,
        branch,
        head,
        dirty,
        error: None,
    }
}

fn current_state_slug(infos: &[RepoInfo]) -> String {
    for i in infos {
        if !i.branch.is_empty() && i.branch != "?" {
            return i.branch.replace('/', "__");
        }
    }
    "run".to_string()
}

fn resolve_repo_paths(
    root: &Path,
    registry: &[(String, RepoCfg)],
    state: &State,
) -> Vec<(String, PathBuf, RepoCfg)> {
    let repos = discover_repos(root, registry);
    let mut out = Vec::new();
    if !state.repos.is_empty() {
        for (n, scfg) in &state.repos {
            if let Some((_, path, rcfg)) = repos.iter().find(|(rn, _, _)| rn == n) {
                out.push((
                    n.clone(),
                    path.clone(),
                    cfg_with_base(Some(rcfg), Some(&scfg.base)),
                ));
            } else if repos.len() == 1 && registry.is_empty() {
                out.push((
                    n.clone(),
                    repos[0].1.clone(),
                    cfg_with_base(Some(&repos[0].2), Some(&scfg.base)),
                ));
            } else {
                out.push((
                    n.clone(),
                    root.join(n),
                    RepoCfg {
                        base: Some(scfg.base.clone()),
                        ..RepoCfg::default()
                    },
                ));
            }
        }
        return out;
    }
    repos
}

fn ensure_git_exclude(root: &Path) {
    let res = git(root, &["rev-parse", "--show-toplevel"], 20);
    if res.code != 0 {
        return;
    }
    let top = PathBuf::from(res.stdout.trim());
    let top_canon = fs::canonicalize(&top).unwrap_or(top.clone());
    if top_canon != root {
        return;
    }
    let exclude = top.join(".git/info/exclude");
    if let Some(parent) = exclude.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let text = fs::read_to_string(&exclude).unwrap_or_default();
    if !text.lines().any(|l| l == ".claude/runs/") {
        let sep = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
        let _ = fs::write(&exclude, format!("{text}{sep}.claude/runs/\n"));
    }
}

fn changed_files(repo: &Path, base: Option<&str>, explicit: &[String]) -> Vec<String> {
    if !explicit.is_empty() {
        let set: BTreeSet<String> = explicit.iter().cloned().collect();
        return set.into_iter().collect();
    }
    let mut files: BTreeSet<String> = BTreeSet::new();
    if let Some(base) = base {
        let mut chosen: Option<String> = None;
        for candidate in [format!("origin/{base}"), base.to_string()] {
            if git(repo, &["rev-parse", "--verify", "--quiet", &candidate], 20).code == 0 {
                chosen = Some(candidate);
                break;
            }
        }
        if let Some(reference) = chosen {
            let mb = git(repo, &["merge-base", "HEAD", &reference], 20);
            if mb.code == 0 {
                let mb_sha = mb.stdout.trim().to_string();
                let out = git(
                    repo,
                    &["diff", "--name-only", &format!("{mb_sha}...HEAD")],
                    20,
                );
                if out.code == 0 {
                    for line in out.stdout.lines().filter(|l| !l.is_empty()) {
                        files.insert(line.to_string());
                    }
                }
            }
        }
    }
    for args in [
        vec!["diff", "--name-only"],
        vec!["diff", "--cached", "--name-only"],
        vec!["ls-files", "--others", "--exclude-standard"],
    ] {
        let out = git(repo, &args, 20);
        if out.code == 0 {
            for line in out.stdout.lines().filter(|l| !l.is_empty()) {
                files.insert(line.to_string());
            }
        }
    }
    files.into_iter().collect()
}

#[derive(Default)]
struct DiffMetrics {
    added: i64,
    deleted: i64,
    text: String,
}

fn diff_metrics(repo: &Path, base: Option<&str>) -> DiffMetrics {
    let mut metrics = DiffMetrics::default();
    let base = match base {
        Some(b) => b,
        None => return metrics,
    };
    let mut chosen: Option<String> = None;
    for candidate in [format!("origin/{base}"), base.to_string()] {
        if git(repo, &["rev-parse", "--verify", "--quiet", &candidate], 20).code == 0 {
            chosen = Some(candidate);
            break;
        }
    }
    let reference = match chosen {
        Some(c) => c,
        None => return metrics,
    };
    let mb = git(repo, &["merge-base", "HEAD", &reference], 20);
    if mb.code != 0 {
        return metrics;
    }
    let mb_sha = mb.stdout.trim().to_string();
    let num = git(repo, &["diff", "--numstat", &format!("{mb_sha}...HEAD")], 20);
    if num.code == 0 {
        for line in num.stdout.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 2 && parts[0].chars().all(|c| c.is_ascii_digit()) && parts[1].chars().all(|c| c.is_ascii_digit()) {
                metrics.added += parts[0].parse::<i64>().unwrap_or(0);
                metrics.deleted += parts[1].parse::<i64>().unwrap_or(0);
            }
        }
    }
    let diff = git(repo, &["diff", "-U3", &format!("{mb_sha}...HEAD")], 20);
    if diff.code == 0 {
        metrics.text = diff.stdout;
    }
    metrics
}

fn push_unique(list: &mut Vec<String>, name: &str) {
    if !name.is_empty() && !list.iter().any(|n| n == name) {
        list.push(name.to_string());
    }
}

fn filename(lower_path: &str) -> &str {
    lower_path.rsplit('/').next().unwrap_or(lower_path)
}

fn has_component(lower_path: &str, names: &[&str]) -> bool {
    lower_path
        .split(|c: char| c == '/' || c == '\\' || c == '.' || c == '_' || c == '-')
        .any(|part| names.contains(&part))
}

fn route_for_files(files: &[String], repo: &Path) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut skills = Vec::new();
    let mut reviewers = Vec::new();
    let mut triggers = Vec::new();
    let has_components_json = repo.join("components.json").exists();
    for raw in files {
        let f = raw.replace('\\', "/");
        let lf = f.to_lowercase();
        if f.is_empty() {
            continue;
        }
        let fname = filename(&lf);
        if f.ends_with(".tsx")
            || f.ends_with(".jsx")
            || lf.contains("/components/")
            || lf.starts_with("components/")
        {
            push_unique(&mut skills, "react-patterns");
            push_unique(&mut reviewers, "react-reviewer");
            push_unique(&mut triggers, "ui");
            if f.ends_with(".tsx") && has_components_json {
                push_unique(&mut skills, "shadcn");
            }
        }
        if f.ends_with(".vue") {
            push_unique(&mut skills, "vue-patterns");
            push_unique(&mut reviewers, "vue-reviewer");
            push_unique(&mut triggers, "ui");
        }
        if lf.contains("/app/")
            || lf.starts_with("app/")
            || lf.contains("/pages/")
            || lf.starts_with("pages/")
            || fname.starts_with("next.config.")
            || fname == "middleware.ts"
            || fname == "middleware.js"
        {
            push_unique(&mut skills, "nextjs-turbopack");
            push_unique(&mut skills, "react-patterns");
            push_unique(&mut reviewers, "react-reviewer");
        }
        if fname.ends_with(".controller.ts")
            || fname.ends_with(".service.ts")
            || fname.ends_with(".module.ts")
            || fname.ends_with(".guard.ts")
            || fname.ends_with(".interceptor.ts")
            || fname.ends_with(".pipe.ts")
            || fname.ends_with(".dto.ts")
            || has_component(
                &lf,
                &[
                    "controllers", "controller", "services", "service", "providers", "provider",
                    "modules", "module", "dto", "guards", "guard", "interceptors", "interceptor",
                    "pipes", "pipe",
                ],
            )
        {
            push_unique(&mut skills, "nestjs-patterns");
            push_unique(&mut skills, "backend-patterns");
            push_unique(&mut reviewers, "typescript-reviewer");
        }
        if f.ends_with(".ts") || f.ends_with(".tsx") || f.ends_with(".js") || f.ends_with(".jsx") {
            push_unique(&mut skills, "typescript-advanced-types");
            push_unique(&mut reviewers, "typescript-reviewer");
        }
        if f.ends_with(".py") {
            push_unique(&mut skills, "python-patterns");
            push_unique(&mut reviewers, "python-reviewer");
            if lf.contains("/tests/")
                || lf.starts_with("tests/")
                || lf.contains("/test/")
                || lf.starts_with("test/")
                || (fname.starts_with("test_") && fname.ends_with(".py"))
                || fname.ends_with("_test.py")
            {
                push_unique(&mut skills, "python-testing");
            }
            if repo.join("manage.py").exists() || lf.contains("django") {
                push_unique(&mut skills, "django-patterns");
                push_unique(&mut reviewers, "django-reviewer");
            }
        }
        if f.ends_with(".sql")
            || lf.contains("/migrations/")
            || lf.contains("/migration/")
            || lf.starts_with("migrations/")
            || lf.starts_with("migration/")
            || has_component(&lf, &["schema"])
        {
            push_unique(&mut skills, "supabase-postgres-best-practices");
            push_unique(&mut skills, "database-migrations");
            push_unique(&mut reviewers, "database-reviewer");
            push_unique(&mut triggers, "database");
        }
        if lf.contains("redis") || lf.contains("cache") {
            push_unique(&mut skills, "redis-patterns");
        }
        if fname.contains("dockerfile") || fname.contains("docker-compose") || fname == "compose.yml" || fname == "compose.yaml" {
            push_unique(&mut skills, "docker-patterns");
        }
        if lf.starts_with(".github/workflows/") {
            push_unique(&mut skills, "ci-cd-and-automation");
        }
        if has_component(
            &lf,
            &[
                "auth", "session", "token", "password", "oauth", "rbac", "permission",
                "permissions", "role", "roles", "secret", "secrets", "security", "guard",
                "guards",
            ],
        ) || lf.contains("auth")
        {
            push_unique(&mut skills, "auth-implementation-patterns");
            push_unique(&mut skills, "security-and-hardening");
            push_unique(&mut reviewers, "security-reviewer");
            push_unique(&mut triggers, "security");
        }
        if lf.contains(".test.") || lf.contains(".spec.") || lf.contains("/tests/") || lf.starts_with("tests/") {
            if lf.ends_with(".ts") || lf.ends_with(".tsx") || lf.ends_with(".js") || lf.ends_with(".jsx") {
                push_unique(&mut skills, "test-driven-development");
            }
            push_unique(&mut triggers, "tests");
        }
    }
    (skills, reviewers, triggers)
}

fn git_full(repo: &Path, rev: &str) -> Option<String> {
    let out = git(
        repo,
        &["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")],
        20,
    );
    if out.code == 0 {
        Some(out.stdout.trim().to_string())
    } else {
        None
    }
}

fn short_sha(repo: &Path, rev: &str) -> String {
    let out = git(repo, &["rev-parse", "--short=12", rev], 20);
    if out.code == 0 {
        out.stdout.trim().to_string()
    } else {
        rev.to_string()
    }
}

fn docs_only(repo: &Path, base_sha: &str, head_sha: &str) -> (bool, Vec<String>) {
    let out = git(
        repo,
        &["diff", "--name-only", &format!("{base_sha}..{head_sha}")],
        20,
    );
    if out.code != 0 {
        return (false, Vec::new());
    }
    let files: Vec<String> = out
        .stdout
        .lines()
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect();
    let ok = files.iter().all(|f| is_docs_path(f));
    (ok, files)
}

fn ansi_strip(text: &str) -> String {
    let mut out = String::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'm' {
                i += 1;
            }
            if i < bytes.len() { i += 1; }
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn state_line_count(path: &Path) -> usize {
    fs::read_to_string(path)
        .map(|s| s.lines().count())
        .unwrap_or(0)
}

fn arg_value(args: &[String], i: &mut usize) -> Option<String> {
    *i += 1;
    args.get(*i).cloned()
}

fn parse_error(flag: &str) -> i32 {
    eprintln!("error: argument {flag}: expected one argument");
    2
}

// ---------- commands ----------

fn cmd_context(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut repo_arg: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--repo" => match arg_value(args, &mut i) {
                Some(v) => repo_arg = Some(v),
                None => return parse_error("--repo"),
            },
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let root = abs_root(root_arg.as_deref());
    let registry = read_registry(&root);
    let repos = discover_repos(&root, &registry);
    let mut infos: Vec<RepoInfo> = repos
        .iter()
        .map(|(name, path, cfg)| repo_info(name, path, cfg))
        .collect();
    if let Some(repo) = repo_arg {
        infos.retain(|i| i.name == repo);
    }
    if infos.is_empty() {
        println!("error=no-git-repo");
        return 1;
    }
    println!("root={}", root.display());
    println!("registry={}", if registry.is_empty() { "no" } else { "yes" });
    println!("repos:");
    let mut any_error = false;
    for inf in &infos {
        if let Some(err) = &inf.error {
            println!("  {} error={}", inf.name, err);
            any_error = true;
            continue;
        }
        println!(
            "  {} slug={} base={} base_source={} branch={} head={} dirty={}",
            inf.name,
            inf.slug,
            inf.base.clone().unwrap_or_else(|| "?".to_string()),
            inf.base_source,
            inf.branch,
            inf.head,
            if inf.dirty { "yes" } else { "no" }
        );
    }
    let state = root
        .join(".claude/runs")
        .join(format!("{}.md", current_state_slug(&infos)));
    println!("state={}", state.display());
    if any_error { 1 } else { 0 }
}

fn cmd_state(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut branch_arg: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--branch" => match arg_value(args, &mut i) {
                Some(v) => branch_arg = Some(v),
                None => return parse_error("--branch"),
            },
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let root = abs_root(root_arg.as_deref());
    let registry = read_registry(&root);
    let repos = discover_repos(&root, &registry);
    let infos: Vec<RepoInfo> = repos
        .iter()
        .map(|(name, path, cfg)| repo_info(name, path, cfg))
        .collect();
    let slug = match branch_arg {
        Some(b) => b.replace('/', "__"),
        None => current_state_slug(&infos),
    };
    ensure_git_exclude(&root);
    let path = root.join(".claude/runs").join(format!("{slug}.md"));
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    println!("{}", path.display());
    0
}

fn cmd_route(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut repo_arg: Option<String> = None;
    let mut files: Vec<String> = Vec::new();
    let mut _diff = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--repo" => match arg_value(args, &mut i) {
                Some(v) => repo_arg = Some(v),
                None => return parse_error("--repo"),
            },
            "--files" => {
                while i + 1 < args.len() && !args[i + 1].starts_with("--") {
                    i += 1;
                    files.push(args[i].clone());
                }
            }
            "--diff" => _diff = true,
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let root = abs_root(root_arg.as_deref());
    let registry = read_registry(&root);
    let mut repos = discover_repos(&root, &registry);
    if let Some(repo) = repo_arg {
        repos.retain(|(n, _, _)| n == &repo);
    }
    if repos.is_empty() {
        println!("error=no-git-repo");
        return 1;
    }
    let mut any_failed = false;
    for (name, path, cfg) in repos {
        let info = repo_info(&name, &path, &cfg);
        if let Some(err) = info.error {
            println!("[{name}] error={err}");
            any_failed = true;
            continue;
        }
        let changed = changed_files(&path, info.base.as_deref(), &files);
        let (skills, mut reviewers, mut triggers) = route_for_files(&changed, &path);
        let metrics = diff_metrics(&path, info.base.as_deref());
        if !metrics.text.is_empty() {
            let low = metrics.text.to_lowercase();
            let sensitive_terms = [
                "axios", "fetch", "http.request", "pg.query", "raw(", "eval(", "innerhtml",
                "upload", "webhook", "stripe", "payment",
            ];
            if sensitive_terms.iter().any(|t| low.contains(t)) {
                push_unique(&mut reviewers, "security-reviewer");
                push_unique(&mut triggers, "security");
            }
            if low.contains("catch") {
                push_unique(&mut reviewers, "silent-failure-hunter");
            }
        }
        println!(
            "[{}] files={} diff={}+/{}-",
            name,
            changed.len(),
            metrics.added,
            metrics.deleted
        );
        if !changed.is_empty() {
            let shown: Vec<&str> = changed.iter().take(12).map(|s| s.as_str()).collect();
            let suffix = if changed.len() > 12 { " …" } else { "" };
            println!("  changed: {}{}", shown.join(", "), suffix);
        }
        println!(
            "  skills: {}",
            if skills.is_empty() { "coding-standards".to_string() } else { skills.join(" ") }
        );
        println!(
            "  reviewers: {}",
            if reviewers.is_empty() { "code-reviewer".to_string() } else { reviewers.join(" ") }
        );
        println!(
            "  triggers: {}",
            if triggers.is_empty() { "none".to_string() } else { triggers.join(" ") }
        );
    }
    if any_failed { 1 } else { 0 }
}

fn cmd_pre_work(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut state_path: Option<String> = None;
    let mut no_fetch = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--state" => match arg_value(args, &mut i) {
                Some(v) => state_path = Some(v),
                None => return parse_error("--state"),
            },
            "--no-fetch" => no_fetch = true,
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let state_path = match state_path {
        Some(s) => PathBuf::from(s),
        None => {
            eprintln!("the following required arguments were not provided: --state <STATE>");
            return 2;
        }
    };
    let root = abs_root(root_arg.as_deref());
    if !state_path.exists() {
        println!("error=state-missing path={}", state_path.display());
        return 1;
    }
    let state = parse_state(&state_path);
    let target = match &state.target_branch {
        Some(t) => t.clone(),
        None => {
            println!("error=target_branch-missing");
            return 1;
        }
    };
    let registry = read_registry(&root);
    let entries = resolve_repo_paths(&root, &registry, &state);
    if entries.is_empty() {
        println!("error=no-repo");
        return 1;
    }
    let mut prepared: Vec<(String, PathBuf, String, String)> = Vec::new();
    for (name, path, cfg) in entries {
        let info = repo_info(&name, &path, &cfg);
        if let Some(err) = info.error {
            println!("repo={name} error={err}");
            return 1;
        }
        if info.dirty {
            println!("repo={name} blocked=dirty-tree");
            return 1;
        }
        let base = cfg
            .base
            .clone()
            .or_else(|| state.repo_base(&name).map(String::from));
        let base = match base {
            Some(b) => b,
            None => {
                println!("repo={name} blocked=base-missing");
                return 1;
            }
        };
        if !no_fetch && git(&path, &["remote", "get-url", "origin"], 20).code == 0 {
            let fetch = git(&path, &["fetch", "--quiet", "origin", &base], 30);
            if fetch.code != 0 {
                println!("repo={name} blocked=fetch-failed base={base}");
                return 1;
            }
        }
        let origin_ref = format!("origin/{base}");
        let base_ref = if git(&path, &["rev-parse", "--verify", "--quiet", &origin_ref], 20).code == 0 {
            origin_ref
        } else {
            base.clone()
        };
        if git(&path, &["rev-parse", "--verify", "--quiet", &base_ref], 20).code != 0 {
            println!("repo={name} blocked=base-ref-missing base={base}");
            return 1;
        }
        prepared.push((name, path, base, base_ref));
    }
    for (name, path, base, base_ref) in prepared {
        let ref_name = format!("refs/heads/{target}");
        let exists = git(&path, &["rev-parse", "--verify", "--quiet", &ref_name], 20).code == 0;
        let res = if exists {
            git(&path, &["checkout", "--quiet", &target], 20)
        } else {
            git(&path, &["checkout", "--quiet", "-b", &target, &base_ref], 20)
        };
        if res.code != 0 {
            println!("repo={name} blocked=checkout-failed target={target}");
            return 1;
        }
        let head = short_sha(&path, "HEAD");
        println!("repo={name} branch={target} base={base} head={head} status=ready");
    }
    println!("pre_work=ready state={}", state_path.display());
    0
}

fn cmd_verify(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut state_arg: Option<String> = None;
    let mut repo_arg: Option<String> = None;
    let mut coverage = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--state" => match arg_value(args, &mut i) {
                Some(v) => state_arg = Some(v),
                None => return parse_error("--state"),
            },
            "--repo" => match arg_value(args, &mut i) {
                Some(v) => repo_arg = Some(v),
                None => return parse_error("--repo"),
            },
            "--coverage" => coverage = true,
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let state_path = match state_arg {
        Some(s) => PathBuf::from(s),
        None => {
            eprintln!("the following required arguments were not provided: --state <STATE>");
            return 2;
        }
    };
    let root = abs_root(root_arg.as_deref());
    if !state_path.exists() {
        println!("error=state-missing path={}", state_path.display());
        return 1;
    }
    let state = parse_state(&state_path);
    let tier = match state.tier.clone() {
        Some(t) if ["lite", "standard", "high-risk"].contains(&t.as_str()) => t,
        _ => {
            println!("error=tier-missing-or-invalid");
            return 1;
        }
    };
    let registry = read_registry(&root);
    let mut entries = resolve_repo_paths(&root, &registry, &state);
    if let Some(repo) = repo_arg {
        entries.retain(|(n, _, _)| n == &repo);
    }
    if entries.is_empty() {
        println!("error=no-repo");
        return 1;
    }
    let slug = state
        .target_branch
        .clone()
        .unwrap_or_else(|| "run".to_string())
        .replace('/', "__");
    struct ResultRow {
        name: String,
        head: String,
        statuses: Vec<String>,
        logdir: PathBuf,
    }
    let mut results: Vec<ResultRow> = Vec::new();
    let mut ok = true;
    for (name, path, cfg) in entries {
        let info = repo_info(&name, &path, &cfg);
        if let Some(err) = info.error {
            println!("repo={name} error={err}");
            ok = false;
            continue;
        }
        if info.dirty {
            println!("repo={name} error=dirty-tree");
            ok = false;
            continue;
        }
        let sha = short_sha(&path, "HEAD");
        let logdir = env::temp_dir().join("martin-verify").join(&slug).join(&name);
        let _ = fs::create_dir_all(&logdir);
        let mut gates = cfg.verify.clone();
        if !gates.iter().any(|(_, v)| v.as_deref().map(|s| !s.is_empty()).unwrap_or(false)) {
            if let Ok(pkg_text) = fs::read_to_string(path.join("package.json")) {
                if let Some(Json::Obj(pkg)) = JsonParser::parse(&pkg_text) {
                    if let Some(Json::Obj(scripts)) = json_get(&pkg, "scripts") {
                        for g in ["build", "test", "lint"] {
                            if json_get(scripts, g).is_some() {
                                gates.push((g.to_string(), Some(format!("npm run {g}"))));
                            }
                        }
                    }
                }
            }
        }
        if coverage {
            if let Some(cov) = &cfg.coverage {
                if let Some(pos) = gates.iter().position(|(k, _)| k == "coverage") {
                    gates[pos].1 = Some(cov.clone());
                } else {
                    gates.push(("coverage".to_string(), Some(cov.clone())));
                }
            }
        }
        let mut statuses: Vec<String> = Vec::new();
        let mut repo_ok = true;
        if gates.iter().any(|(_, v)| v.as_deref().map(|s| !s.is_empty()).unwrap_or(false)) {
            println!("repo={name} sha={sha} tier={tier}");
            for (gate, cmd) in &gates {
                let cmd = match cmd {
                    Some(c) if !c.is_empty() => c.clone(),
                    _ => {
                        println!("  SKIP {gate} (no command)");
                        statuses.push(format!("{gate}:SKIP"));
                        continue;
                    }
                };
                let log_path = logdir.join(format!("{gate}.log"));
                println!("  RUN {gate} -> {cmd}");
                let rc = run_shell_log(&cmd, &path, &log_path, 900);
                if rc == 0 {
                    println!("  PASS {gate} log={}", log_path.display());
                    statuses.push(format!("{gate}:PASS"));
                } else {
                    println!("  FAIL {gate} log={}", log_path.display());
                    let text = fs::read_to_string(&log_path).unwrap_or_default();
                    let lines: Vec<&str> = text.lines().collect();
                    let start = lines.len().saturating_sub(15);
                    for line in &lines[start..] {
                        println!("    {line}");
                    }
                    statuses.push(format!("{gate}:FAIL"));
                    repo_ok = false;
                    break;
                }
                if !git(&path, &["status", "--porcelain"], 20).stdout.trim().is_empty() {
                    println!("  TREE_MUTATED after {gate}");
                    statuses.push(format!("{gate}:TREE_MUTATED"));
                    repo_ok = false;
                    break;
                }
            }
            if repo_ok
                && statuses.iter().all(|s| {
                    let v = s.split(':').nth(1).unwrap_or("");
                    v == "SKIP" || v == "NOT_APPLICABLE"
                })
            {
                println!("  NO_GATES ran");
                statuses.push("NO_GATES:NOT_RUN".to_string());
                repo_ok = false;
            }
        } else if root.join(".claude/verify.sh").exists() {
            let log_path = logdir.join("verify-sh.log");
            println!("repo={name} sha={sha} tier={tier} -> verify.sh");
            let rc = run_shell_log(
                &format!("bash .claude/verify.sh {name}"),
                &root,
                &log_path,
                900,
            );
            let out = ansi_strip(&fs::read_to_string(&log_path).unwrap_or_default());
            for line in out.lines() {
                let mut parts = line.trim_start().split_whitespace();
                if let (Some(status), Some(gate)) = (parts.next(), parts.next()) {
                    if ["PASS", "FAIL", "SKIP"].contains(&status) {
                        let st = if status == "SKIP" { "NOT_APPLICABLE" } else { status };
                        statuses.push(format!("{gate}:{st}"));
                    }
                }
            }
            if rc == 0 {
                println!("  PASS verify.sh logs={}", logdir.display());
                if statuses.is_empty() {
                    statuses.push("verify.sh:PASS".to_string());
                }
            } else {
                println!("  FAIL verify.sh log={}", log_path.display());
                let lines: Vec<&str> = out.lines().collect();
                let start = lines.len().saturating_sub(15);
                for line in &lines[start..] {
                    println!("    {line}");
                }
                repo_ok = false;
                if statuses.is_empty() {
                    statuses.push("verify.sh:FAIL".to_string());
                }
            }
            if repo_ok && !git(&path, &["status", "--porcelain"], 20).stdout.trim().is_empty() {
                println!("  TREE_MUTATED");
                statuses.push("tree:MUTATED".to_string());
                repo_ok = false;
            }
        } else {
            println!("repo={name} error=no-gates-config (add .claude/repos.json or .claude/verify.sh)");
            repo_ok = false;
        }
        results.push(ResultRow {
            name,
            head: sha,
            statuses,
            logdir,
        });
        if !repo_ok {
            ok = false;
        }
    }
    if !ok {
        println!("verify=FAIL");
        return 1;
    }
    let mut remove: Vec<String> = Vec::new();
    let mut append: Vec<String> = Vec::new();
    for r in &results {
        remove.push(format!("CODE_VERIFIED_AT {}=", r.name));
        remove.push(format!("VERIFIED_AT {}=", r.name));
        remove.push(format!("VERIFY {} ", r.name));
        append.push(format!("CODE_VERIFIED_AT {}={}", r.name, r.head));
        append.push(format!("VERIFIED_AT {}={}", r.name, r.head));
        append.push(format!(
            "VERIFY {} tier={} gates={} log={} status=PASS",
            r.name,
            tier,
            r.statuses.join(","),
            r.logdir.display()
        ));
    }
    rewrite_state_lines(&state_path, &remove, &append);
    println!("verify=PASS state={}", state_path.display());
    0
}

fn cmd_certify(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut state_arg: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--state" => match arg_value(args, &mut i) {
                Some(v) => state_arg = Some(v),
                None => return parse_error("--state"),
            },
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let state_path = match state_arg {
        Some(s) => PathBuf::from(s),
        None => {
            eprintln!("the following required arguments were not provided: --state <STATE>");
            return 2;
        }
    };
    let root = abs_root(root_arg.as_deref());
    if !state_path.exists() {
        println!("error=state-missing path={}", state_path.display());
        return 1;
    }
    let state = parse_state(&state_path);
    let registry = read_registry(&root);
    let entries = resolve_repo_paths(&root, &registry, &state);
    if entries.is_empty() {
        println!("error=no-repo");
        return 1;
    }
    let mut updates: Vec<String> = Vec::new();
    let mut docs_only_any = false;
    for (name, path, cfg) in entries {
        let info = repo_info(&name, &path, &cfg);
        if info.error.is_some() || info.dirty {
            println!("repo={name} error=dirty-or-missing");
            return 1;
        }
        let head_full = git_full(&path, "HEAD").unwrap_or_default();
        let head_short = short_sha(&path, "HEAD");
        let code_sha = match state.code_verified.get(&name) {
            Some(s) => s.clone(),
            None => {
                println!("repo={name} error=CODE_VERIFIED_AT-missing (run verify first)");
                return 1;
            }
        };
        let code_full = match git_full(&path, &code_sha) {
            Some(s) => s,
            None => {
                println!("repo={name} error=CODE_VERIFIED_AT-unknown sha={code_sha}");
                return 1;
            }
        };
        if code_full == head_full {
            updates.push(format!("VERIFIED_AT {name}={head_short}"));
            println!("repo={name} head={head_short} docs_only=no status=certified");
            continue;
        }
        let anc = git(&path, &["merge-base", "--is-ancestor", &code_full, &head_full], 20);
        if anc.code != 0 {
            println!("repo={name} error=HEAD-not-descendant-of-CODE_VERIFIED_AT");
            return 1;
        }
        let (good, files) = docs_only(&path, &code_full, &head_full);
        if !good {
            let shown: Vec<&str> = files.iter().take(8).map(|s| s.as_str()).collect();
            println!(
                "repo={name} error=non-docs-changed-since-CODE_VERIFIED_AT files={}",
                shown.join(",")
            );
            return 1;
        }
        updates.push(format!("VERIFIED_AT {name}={head_short}"));
        docs_only_any = true;
        println!(
            "repo={name} head={head_short} docs_only=yes files={} status=certified",
            files.len()
        );
    }
    rewrite_state_lines(&state_path, &["VERIFIED_AT ".to_string()], &updates);
    if docs_only_any {
        println!("certify=PASS docs_only=yes");
    } else {
        println!("certify=PASS");
    }
    0
}

#[allow(unused_assignments)]
fn cmd_pre_pr(args: &[String]) -> i32 {
    let mut root_arg: Option<String> = None;
    let mut state_arg: Option<String> = None;
    let mut repo_arg: Option<String> = None;
    let mut no_fetch = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => match arg_value(args, &mut i) {
                Some(v) => root_arg = Some(v),
                None => return parse_error("--root"),
            },
            "--state" => match arg_value(args, &mut i) {
                Some(v) => state_arg = Some(v),
                None => return parse_error("--state"),
            },
            "--repo" => match arg_value(args, &mut i) {
                Some(v) => repo_arg = Some(v),
                None => return parse_error("--repo"),
            },
            "--no-fetch" => no_fetch = true,
            other => {
                eprintln!("unrecognized argument: {other}");
                return 2;
            }
        }
        i += 1;
    }
    let state_path = state_arg.map(PathBuf::from);
    let state_path = match state_path {
        Some(p) if p.exists() => p,
        other => {
            println!(
                "error=state-missing path={}",
                other.map(|p| p.display().to_string()).unwrap_or_else(|| "None".to_string())
            );
            return 1;
        }
    };
    let root = abs_root(root_arg.as_deref());
    let state = parse_state(&state_path);
    let registry = read_registry(&root);
    let mut entries = resolve_repo_paths(&root, &registry, &state);
    if let Some(repo) = repo_arg {
        entries.retain(|(n, _, _)| n == &repo);
    }
    if entries.is_empty() {
        println!("error=no-git-repo");
        return 1;
    }
    let tier = state.tier.clone();
    let mut problems: Vec<String> = Vec::new();
    let state_lines = state_line_count(&state_path);
    println!("state={} lines={}", state_path.display(), state_lines);
    if state_lines > 100 {
        problems.push(format!("state-too-large:{state_lines}"));
    }
    for (name, path, cfg) in entries {
        let info = repo_info(&name, &path, &cfg);
        if let Some(err) = info.error {
            println!("repo={name} error={err}");
            problems.push(format!("{name}:{err}"));
            continue;
        }
        let base = cfg.base.clone().or_else(|| info.base.clone());
        let branch = info.branch.clone();
        let head_short = info.head.clone();
        let head_full = git_full(&path, "HEAD").unwrap_or_default();
        let clean = !info.dirty;
        let code_sha = state.code_verified.get(&name).cloned();
        let verified_sha = state.verified.get(&name).cloned();
        let mut cert_status = "ok".to_string();
        let mut docs_only_files: Vec<String> = Vec::new();
        if code_sha.is_none() {
            cert_status = "missing-code-verified".to_string();
        } else if verified_sha.is_none() {
            cert_status = "missing-verified".to_string();
        } else {
            let vs = verified_sha.as_ref().unwrap();
            let cs = code_sha.as_ref().unwrap();
            let verified_full = git_full(&path, vs);
            let code_full = git_full(&path, cs);
            match (verified_full, code_full) {
                (Some(vf), Some(cf)) => {
                    if vf != head_full {
                        cert_status = "verified-sha-mismatch".to_string();
                    } else if vf != cf {
                        let (ok_docs, files) = docs_only(&path, &cf, &vf);
                        if ok_docs {
                            cert_status = "docs-only".to_string();
                            docs_only_files = files;
                        } else {
                            cert_status = "code-changed-after-verify".to_string();
                        }
                    }
                }
                _ => cert_status = "unknown-sha".to_string(),
            }
        }
        let changed = changed_files(&path, base.as_deref(), &[]);
        let metrics = diff_metrics(&path, base.as_deref());
        let sensitive = changed.iter().any(|f| is_sensitive_path(f));
        let mut tier_status = "ok".to_string();
        match tier.as_deref() {
            Some(t) if ["lite", "standard", "high-risk"].contains(&t) => {
                if t != "high-risk" && sensitive {
                    tier_status = "mismatch-sensitive".to_string();
                } else if t == "lite" && (changed.len() > 5 || metrics.added + metrics.deleted > 30) {
                    tier_status = "mismatch-scope".to_string();
                }
            }
            _ => tier_status = "missing-invalid".to_string(),
        }
        let mut base_drift = "unknown".to_string();
        let mut base_warning = String::new();
        let mut fetch_state = "skip".to_string();
        let origin_exists = git(&path, &["remote", "get-url", "origin"], 20).code == 0;
        if origin_exists && base.is_some() && !no_fetch {
            let fetch = git(&path, &["fetch", "--quiet", "origin", base.as_ref().unwrap()], 30);
            fetch_state = if fetch.code == 0 { "ok" } else { "failed" }.to_string();
        }
        let mut base_full: Option<String> = None;
        if let Some(b) = &base {
            for reference in [format!("origin/{b}"), format!("refs/heads/{b}")] {
                let res = git(&path, &["rev-parse", "--verify", "--quiet", &reference], 20);
                if res.code == 0 {
                    base_full = Some(res.stdout.trim().to_string());
                    break;
                }
            }
        }
        if let Some(base_sha) = &base_full {
            let mb = git(&path, &["merge-base", "HEAD", base_sha], 20);
            if mb.code != 0 {
                base_drift = "unrelated-history".to_string();
            } else {
                let mb_sha = mb.stdout.trim().to_string();
                let behind = git(
                    &path,
                    &["rev-list", "--count", &format!("HEAD..{base_sha}")],
                    20,
                );
                if behind.code == 0 && behind.stdout.trim() == "0" {
                    base_drift = "none".to_string();
                } else {
                    let mt = git(&path, &["merge-tree", "--write-tree", "HEAD", base_sha], 20);
                    if mt.code == 0 {
                        base_drift = "mergeable".to_string();
                        let base_files = git(
                            &path,
                            &["diff", "--name-only", &format!("{mb_sha}..{base_sha}")],
                            20,
                        );
                        let shared_hit = |line: &str| {
                            let low = line.to_lowercase();
                            if low.contains("lock") {
                                return true;
                            }
                            low.split('/').any(|part| {
                                let part = part.trim();
                                matches!(
                                    part,
                                    "type" | "types" | "dto" | "schema" | "migration" | "migrations"
                                        | "openapi" | "swagger" | "proto"
                                ) || part.starts_with("schema.")
                                    || part.starts_with("migration")
                                    || part.starts_with("openapi.")
                                    || part.starts_with("swagger.")
                                    || part.starts_with("proto.")
                            })
                        };
                        let hits: Vec<String> = base_files
                            .stdout
                            .lines()
                            .filter(|l| !l.is_empty() && shared_hit(l))
                            .take(5)
                            .map(String::from)
                            .collect();
                        if !hits.is_empty() {
                            base_warning = format!("shared:{}", hits.join(","));
                        }
                    } else if mt.code == 1 {
                        base_drift = "conflict".to_string();
                    } else {
                        let base_files = git(
                            &path,
                            &["diff", "--name-only", &format!("{mb_sha}..{base_sha}")],
                            20,
                        );
                        let head_files = git(
                            &path,
                            &["diff", "--name-only", &format!("{mb_sha}..HEAD")],
                            20,
                        );
                        let bf: BTreeSet<String> = base_files
                            .stdout
                            .lines()
                            .filter(|l| !l.is_empty())
                            .map(String::from)
                            .collect();
                        let hf: BTreeSet<String> = head_files
                            .stdout
                            .lines()
                            .filter(|l| !l.is_empty())
                            .map(String::from)
                            .collect();
                        let overlap: Vec<String> = bf.intersection(&hf).take(5).cloned().collect();
                        base_drift = if overlap.is_empty() {
                            "mergeable".to_string()
                        } else {
                            format!("conflict:{}", overlap.join(","))
                        };
                    }
                }
            }
        } else if !origin_exists {
            base_drift = "no-origin".to_string();
        } else {
            base_drift = "base-ref-missing".to_string();
        }
        println!(
            "repo={} branch={} base={} head={} clean={} tier={}({}) files={} diff={}+/{}- fetch={} base_drift={} cert={} verified={} code={}",
            name,
            branch,
            base.clone().unwrap_or_else(|| "?".to_string()),
            head_short,
            if clean { "yes" } else { "no" },
            tier.clone().unwrap_or_else(|| "?".to_string()),
            tier_status,
            changed.len(),
            metrics.added,
            metrics.deleted,
            fetch_state,
            base_drift,
            cert_status,
            verified_sha.unwrap_or_else(|| "missing".to_string()),
            code_sha.unwrap_or_else(|| "missing".to_string())
        );
        if !docs_only_files.is_empty() {
            let shown: Vec<&str> = docs_only_files.iter().take(8).map(|s| s.as_str()).collect();
            println!("  docs_only={}", shown.join(","));
        }
        if !base_warning.is_empty() {
            println!("  base_warning={base_warning}");
        }
        if !clean {
            problems.push(format!("{name}:dirty"));
        }
        if fetch_state == "failed" {
            problems.push(format!("{name}:fetch-failed"));
        }
        if cert_status != "ok" && cert_status != "docs-only" {
            problems.push(format!("{name}:{cert_status}"));
        }
        if tier_status != "ok" {
            problems.push(format!("{name}:tier-{tier_status}"));
        }
        if base_drift.starts_with("conflict")
            || base_drift == "unrelated-history"
            || base_drift == "base-ref-missing"
        {
            problems.push(format!("{name}:base-drift-{base_drift}"));
        }
        if base_drift == "no-origin" {
            println!("  note=no-origin (cannot verify remote base drift)");
        }
    }
    if !problems.is_empty() {
        println!("pre_pr=BLOCKED problems={}", problems.join(","));
        return 1;
    }
    println!("pre_pr=ok");
    0
}

fn print_help() {
    println!(
        "Deterministic helpers for the martin workflow\n\nUsage:\n  martin-ctl context   [--root DIR] [--repo NAME]\n  martin-ctl state     [--root DIR] [--branch BRANCH]\n  martin-ctl pre-work  --state FILE [--root DIR] [--no-fetch]\n  martin-ctl verify    --state FILE [--root DIR] [--repo NAME] [--coverage]\n  martin-ctl certify   --state FILE [--root DIR]\n  martin-ctl route     [--root DIR] [--repo NAME] [--files FILE ... | --diff]\n  martin-ctl pre-pr    --state FILE [--root DIR] [--repo NAME] [--no-fetch]"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_objects_with_order() {
        let json = r#"{"_meta":1,"app":{"slug":"org/app","base":"main","verify":{"build":"true","lint":null}}}"#;
        let value = JsonParser::parse(json).unwrap();
        let obj = value.as_obj().unwrap();
        assert_eq!(obj.len(), 2);
        let app = json_get(obj, "app").unwrap().as_obj().unwrap();
        assert_eq!(json_get(app, "slug").unwrap().as_str(), Some("org/app"));
        let verify = json_get(app, "verify").unwrap().as_obj().unwrap();
        assert_eq!(verify[0].0, "build");
        assert_eq!(json_get(verify, "lint").unwrap().as_str(), None);
    }

    #[test]
    fn docs_and_sensitive_paths() {
        assert!(is_docs_path("README.md"));
        assert!(is_docs_path("docs/design.md"));
        assert!(!is_docs_path("src/auth/login.ts"));
        assert!(is_sensitive_path("src/auth/login.ts"));
        assert!(is_sensitive_path("db/migrations/001.sql"));
        assert!(!is_sensitive_path("src/app.ts"));
    }

    #[test]
    fn parses_edge_state_keys() {
        assert_eq!(parse_key_sha("CODE_VERIFIED_AT app=abcdef123456", "CODE_VERIFIED_AT"), Some(("app".to_string(), "abcdef123456".to_string())));
        assert_eq!(parse_key_sha("VERIFIED_AT app=zzzz", "VERIFIED_AT"), None);
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        std::process::exit(2);
    }
    let code = match args[0].as_str() {
        "context" => cmd_context(&args[1..]),
        "state" => cmd_state(&args[1..]),
        "pre-work" => cmd_pre_work(&args[1..]),
        "verify" => cmd_verify(&args[1..]),
        "certify" => cmd_certify(&args[1..]),
        "route" => cmd_route(&args[1..]),
        "pre-pr" => cmd_pre_pr(&args[1..]),
        "-h" | "--help" | "help" => {
            print_help();
            0
        }
        other => {
            eprintln!("error: unrecognized subcommand '{other}'");
            print_help();
            2
        }
    };
    std::process::exit(code);
}
