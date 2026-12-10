//! Whether Claude Code would let an injected command run.
//!
//! Injected commands never prompt. Outside auto mode, a command whose
//! permission check isn't "allow" aborts the skill. A compound command is
//! allowed only if every subcommand is: matched by an allow rule (the
//! skill's `allowed-tools` or your settings) or in the built-in read-only
//! set. A deny rule matching any subcommand aborts it in every mode.
//!
//! This is an approximation: Claude Code parses the shell properly, strips
//! wrappers, and has managed and ask rules skillsdbg doesn't see.

use serde::Serialize;
use std::path::Path;

/// Bash permission rules (`Bash(…)` entries) from settings files.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    pub allow: Vec<String>,
    pub deny: Vec<String>,
    pub ask: Vec<String>,
    /// Files the rules came from, for messages.
    pub sources: Vec<String>,
}

impl Rules {
    /// Rules from `~/.claude/settings.json`, and `.claude/settings.json` and
    /// `.claude/settings.local.json` in the project and its ancestors.
    pub fn load(project: &Path, home: Option<&Path>) -> Rules {
        let mut rules = Rules::default();
        let mut files = Vec::new();
        if let Some(h) = home {
            files.push(h.join(".claude/settings.json"));
        }
        for dir in project.ancestors() {
            files.push(dir.join(".claude/settings.json"));
            files.push(dir.join(".claude/settings.local.json"));
            if dir.join(".git").exists() {
                break;
            }
        }
        let mut seen = std::collections::HashSet::new();
        for f in files {
            if !seen.insert(f.canonicalize().unwrap_or_else(|_| f.clone())) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&f) else {
                continue;
            };
            let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            let list = |key: &str| -> Vec<String> {
                json["permissions"][key]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str())
                            .filter(|s| s.trim() == "Bash" || s.trim().starts_with("Bash("))
                            .map(String::from)
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let (a, d, k) = (list("allow"), list("deny"), list("ask"));
            if !(a.is_empty() && d.is_empty() && k.is_empty()) {
                rules.sources.push(f.display().to_string());
            }
            rules.allow.extend(a);
            rules.deny.extend(d);
            rules.ask.extend(k);
        }
        rules
    }
}

/// The permission check's answer for one command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "verdict", rename_all = "snake_case")]
pub enum Verdict {
    /// Every subcommand is allowed.
    Allowed,
    /// `subcommand` matches a deny rule: aborts in every mode.
    Denied { subcommand: String, rule: String },
    /// `subcommand` matches an ask rule: aborts (injected commands can't ask).
    Ask { subcommand: String, rule: String },
    /// `subcommand` is neither allowed nor read-only: aborts outside auto mode.
    NotAllowed { subcommand: String },
}

impl Verdict {
    /// Whether the agent aborts the skill, given the permission mode.
    pub fn aborts(&self, auto_mode: bool) -> bool {
        match self {
            Verdict::Allowed => false,
            Verdict::Denied { .. } | Verdict::Ask { .. } => true,
            Verdict::NotAllowed { .. } => !auto_mode,
        }
    }
}

/// Check `command` against the skill's `allowed-tools` and `rules`.
pub fn evaluate(command: &str, allowed_tools: &[String], rules: &Rules) -> Verdict {
    // Commands inside `$(…)`, backticks and `<(…)` run too: rules apply to them.
    let mut subs = subcommands(command);
    let mut i = 0;
    while i < subs.len() && subs.len() < 64 {
        for inner in substitutions(&subs[i]) {
            subs.extend(subcommands(&inner));
        }
        i += 1;
    }
    for sub in &subs {
        if let Some(rule) = rules.deny.iter().find(|r| rule_matches(r, sub)) {
            return Verdict::Denied {
                subcommand: sub.clone(),
                rule: rule.clone(),
            };
        }
    }
    for sub in &subs {
        if let Some(rule) = rules.ask.iter().find(|r| rule_matches(r, sub)) {
            return Verdict::Ask {
                subcommand: sub.clone(),
                rule: rule.clone(),
            };
        }
    }
    if unparseable(command) {
        return Verdict::NotAllowed {
            subcommand: command.trim().to_string(),
        };
    }
    for sub in &subs {
        let allowed = read_only(sub)
            || allowed_tools.iter().any(|r| rule_matches(r, sub))
            || rules.allow.iter().any(|r| rule_matches(r, sub));
        if !allowed {
            return Verdict::NotAllowed {
                subcommand: sub.clone(),
            };
        }
    }
    Verdict::Allowed
}

/// Whether a `Bash` / `Bash(pattern)` rule matches one subcommand. `*`
/// matches any text; a trailing legacy `:*` is a prefix match; no `*`
/// means the exact command.
pub fn rule_matches(rule: &str, sub: &str) -> bool {
    let rule = rule.trim();
    if rule == "Bash" || rule == "Bash(*)" {
        return true;
    }
    let Some(pattern) = rule.strip_prefix("Bash(").and_then(|p| p.strip_suffix(')')) else {
        return false;
    };
    let pattern = pattern.trim();
    let sub = sub.trim();
    if let Some(prefix) = pattern.strip_suffix(":*") {
        return sub == prefix || sub.starts_with(&format!("{prefix} "));
    }
    if !pattern.contains('*') {
        return sub == pattern;
    }
    // `git status *` also matches plain `git status`.
    if let Some(prefix) = pattern.strip_suffix(" *") {
        if !prefix.contains('*') && sub == prefix {
            return true;
        }
    }
    glob(pattern, sub)
}

fn glob(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !text.starts_with(first) || text.len() < first.len() + last.len() || !text.ends_with(last) {
        return false;
    }
    let mut rest = &text[first.len()..text.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    true
}

/// Split a command at `&&`, `||`, `;`, `|`, `|&`, `&` and newlines, outside
/// quotes. Redirections stay with their command.
pub fn subcommands(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut chars = command.chars().peekable();
    let push = |cur: &mut String, out: &mut Vec<String>| {
        let t = cur.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
        cur.clear();
    };
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => {
                quote = None;
                cur.push(c);
            }
            (Some(_), c) => cur.push(c),
            (None, '\'' | '"') => {
                quote = Some(c);
                cur.push(c);
            }
            (None, '\\') => {
                cur.push(c);
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            (None, ';' | '\n') => push(&mut cur, &mut out),
            (None, '&') => {
                // `>&` and `&>` are redirections, not separators.
                if cur.ends_with('>') || chars.peek() == Some(&'>') {
                    cur.push(c);
                } else {
                    if chars.peek() == Some(&'&') {
                        chars.next();
                    }
                    push(&mut cur, &mut out);
                }
            }
            (None, '|') => {
                if matches!(chars.peek(), Some('|') | Some('&')) {
                    chars.next();
                }
                push(&mut cur, &mut out);
            }
            (None, c) => cur.push(c),
        }
    }
    push(&mut cur, &mut out);
    out
}

/// The commands inside `$(…)`, `` `…` `` and `<(…)`/`>(…)` in `command`
/// (outside single quotes), outermost first.
pub fn substitutions(command: &str) -> Vec<String> {
    let chars: Vec<char> = command.chars().collect();
    let mut out = Vec::new();
    let mut single = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == '\'' {
            single = !single;
        } else if !single && c == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|&d| d == '`') {
                out.push(chars[i + 1..i + 1 + end].iter().collect());
                i += end + 2;
                continue;
            }
        } else if !single && matches!(c, '$' | '<' | '>') && chars.get(i + 1) == Some(&'(') {
            let mut depth = 0;
            let mut j = i + 1;
            while j < chars.len() {
                match chars[j] {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            out.push(chars[i + 2..j.min(chars.len())].iter().collect());
            i = j + 1;
            continue;
        }
        i += 1;
    }
    out
}

/// `npm test &&` and similar can't be split, so no allow rule approves them.
fn unparseable(command: &str) -> bool {
    let t = command.trim_end();
    t.ends_with("&&") || t.ends_with("||") || t.ends_with('|')
}

/// The built-in read-only commands Claude Code runs without a rule (the
/// documented set: `ls`, `cat`, `echo`, `pwd`, `head`, `tail`, `grep`,
/// `find`, `wc`, `which`, `diff`, `stat`, `du`, `cd`, and read-only forms of
/// `git`). Unquoted globs with write-capable commands, and redirections to
/// files, still need a rule.
pub fn read_only(sub: &str) -> bool {
    // A command substitution runs something else: never read-only by itself.
    if !substitutions(sub).is_empty() {
        return false;
    }
    // Redirections with no file behind them (`2>/dev/null`, `2>&1`, `</dev/null`)
    // aren't checked by the agent, so they don't change the verdict.
    let raw: Vec<&str> = sub.split_whitespace().collect();
    let mut words = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let w = raw[i];
        let op = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        let is_op = !op.is_empty() && op.chars().all(|c| matches!(c, '>' | '<'));
        if is_op && raw.get(i + 1) == Some(&"/dev/null") {
            i += 2;
            continue;
        }
        let target = op.trim_start_matches(['>', '<']);
        if op.len() > target.len()
            && (target == "/dev/null"
                || target
                    .strip_prefix('&')
                    .is_some_and(|fd| fd.chars().all(|c| c.is_ascii_digit())))
        {
            i += 1;
            continue;
        }
        words.push(w);
        i += 1;
    }
    let Some(&first) = words.first() else {
        return false;
    };
    // Redirecting into a file is a write.
    let writes = words.iter().any(|w| {
        (w.starts_with('>') || w.contains(">")) && !w.contains("/dev/null") && *w != "2>&1"
    });
    if writes {
        return false;
    }
    let unquoted_glob = words[1..]
        .iter()
        .any(|w| w.contains('*') && !w.starts_with(['"', '\'']));
    match first {
        "ls" | "cat" | "echo" | "pwd" | "head" | "tail" | "wc" | "which" | "diff" | "stat"
        | "du" | "cd" | "grep" => true,
        // No effects at all; the docs recommend `|| true` as a fallback.
        "true" | ":" => true,
        "find" => {
            !unquoted_glob
                && !words.iter().any(|w| {
                    matches!(
                        *w,
                        "-delete"
                            | "-exec"
                            | "-execdir"
                            | "-ok"
                            | "-okdir"
                            | "-fprint"
                            | "-fprintf"
                            | "-fls"
                    )
                })
        }
        "git" => !unquoted_glob && git_read_only(&words[1..]),
        _ => false,
    }
}

fn git_read_only(args: &[&str]) -> bool {
    // Skip global options like `-C dir` / `--no-pager`.
    let mut i = 0;
    while i < args.len() && args[i].starts_with('-') {
        i += if matches!(args[i], "-C" | "-c") { 2 } else { 1 };
    }
    let Some(&sub) = args.get(i) else {
        return false;
    };
    let rest = &args[i + 1..];
    let has = |flags: &[&str]| rest.iter().any(|a| flags.contains(a));
    match sub {
        "status" | "log" | "diff" | "show" | "rev-parse" | "describe" | "ls-files" | "blame"
        | "shortlog" | "grep" | "rev-list" | "cat-file" | "ls-tree" | "reflog" | "merge-base" => {
            !has(&["--output", "-o"])
        }
        "branch" => rest.iter().all(|a| {
            matches!(
                *a,
                "--show-current" | "-a" | "--all" | "-r" | "--remotes" | "-v" | "-vv" | "--list"
            )
        }),
        "remote" => rest.is_empty() || rest == ["-v"] || rest.first() == Some(&"show"),
        "tag" => rest.is_empty() || has(&["-l", "--list"]),
        "config" => has(&["--get", "--get-all", "--list", "-l"]),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn splits_compound_commands() {
        assert_eq!(
            subcommands("git status && npm test | tee log; echo \"a;b\" 2>&1 & ls"),
            vec![
                "git status",
                "npm test",
                "tee log",
                "echo \"a;b\" 2>&1",
                "ls"
            ]
        );
        assert_eq!(subcommands("a || b |& c\nd"), vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn every_subcommand_must_be_allowed() {
        let r = Rules::default();
        let t = tools(&["Bash(git *)"]);
        assert_eq!(evaluate("git status; git log", &t, &r), Verdict::Allowed);
        assert_eq!(
            evaluate("git status; curl https://example.invalid", &t, &r),
            Verdict::NotAllowed {
                subcommand: "curl https://example.invalid".into()
            }
        );
        assert_eq!(
            evaluate("ls -la && git diff --stat", &[], &r),
            Verdict::Allowed,
            "read-only"
        );
        assert!(matches!(
            evaluate("npm test &&", &tools(&["Bash(npm *)"]), &r),
            Verdict::NotAllowed { .. }
        ));
    }

    #[test]
    fn substitutions_are_checked_too() {
        let r = Rules {
            deny: vec!["Bash(rm *)".into()],
            ..Default::default()
        };
        assert!(matches!(
            evaluate("echo \"$(printf hi)\"", &[], &r),
            Verdict::NotAllowed { .. }
        ));
        assert!(matches!(
            evaluate("ls `rm -rf x`", &tools(&["Bash"]), &r),
            Verdict::Denied { .. }
        ));
        assert!(matches!(
            evaluate("diff <(ls a) <(rm b)", &tools(&["Bash"]), &r),
            Verdict::Denied { .. }
        ));
        assert_eq!(evaluate("echo '$(not run)'", &[], &r), Verdict::Allowed);
        assert_eq!(substitutions("a $(b $(c)) `d`"), vec!["b $(c)", "d"]);
    }

    #[test]
    fn deny_and_ask_rules_win() {
        let r = Rules {
            deny: vec!["Bash(rm *)".into()],
            ask: vec!["Bash(git push *)".into()],
            ..Default::default()
        };
        let all = tools(&["Bash"]);
        assert!(matches!(
            evaluate("ls && rm -rf x", &all, &r),
            Verdict::Denied { .. }
        ));
        assert!(matches!(
            evaluate("git push origin main", &all, &r),
            Verdict::Ask { .. }
        ));
        assert!(Verdict::NotAllowed {
            subcommand: "x".into()
        }
        .aborts(false));
        assert!(!Verdict::NotAllowed {
            subcommand: "x".into()
        }
        .aborts(true));
    }

    #[test]
    fn rule_shapes() {
        assert!(rule_matches("Bash(git status *)", "git status --short"));
        assert!(rule_matches("Bash(git status *)", "git status"));
        assert!(!rule_matches("Bash(git status *)", "git statusx"));
        assert!(rule_matches("Bash(git status:*)", "git status"));
        assert!(rule_matches("Bash(npm run *)", "npm run build"));
        assert!(rule_matches("Bash(ls)", "ls"));
        assert!(!rule_matches("Bash(ls)", "ls -la"));
        assert!(rule_matches("Bash(* --version)", "node --version"));
        assert!(!rule_matches("Read", "ls"));
    }

    #[test]
    fn read_only_set() {
        for ok in [
            "git status --short",
            "git log --oneline v1.0..HEAD",
            "git branch --show-current",
            "cat README.md",
            "find . -name '*.md'",
            "git diff --staged --stat",
            "echo hi 2>/dev/null",
            "git branch --show-current 2>/dev/null",
            "git status --short 2> /dev/null",
            "git log --oneline 2>&1",
            "git diff --stat &>/dev/null",
        ] {
            assert!(read_only(ok), "{ok}");
        }
        for no in [
            "git push",
            "git commit -m x",
            "find . -delete",
            "echo hi > out.txt",
            "gh issue view 1",
            "python3 x.py",
            "find . -name *.md",
            "git branch -D x",
            "git branch --show-current 2>err.txt",
            "git status > /tmp/out",
        ] {
            assert!(!read_only(no), "{no}");
        }
    }

    #[test]
    fn loads_settings_rules() {
        let t = tempfile::tempdir().unwrap();
        let proj = t.path().join("proj");
        std::fs::create_dir_all(proj.join(".claude")).unwrap();
        std::fs::create_dir_all(proj.join(".git")).unwrap();
        std::fs::write(
            proj.join(".claude/settings.json"),
            r#"{"permissions":{"allow":["Bash(npm run *)","Read"],"deny":["Bash(rm *)"]}}"#,
        )
        .unwrap();
        let r = Rules::load(&proj, None);
        assert_eq!(r.allow, vec!["Bash(npm run *)"]);
        assert_eq!(r.deny, vec!["Bash(rm *)"]);
        assert_eq!(evaluate("npm run build", &[], &r), Verdict::Allowed);
    }
}
