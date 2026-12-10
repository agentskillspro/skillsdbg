//! Turning a SKILL.md into the text the agent receives, the way Claude Code
//! does it (<https://code.claude.com/docs/en/skills>):
//!
//! 1. Before it runs, only the listing line (name, description and
//!    `when_to_use`, cut at 1536 characters) is in context.
//! 2. On `/name args`, argument placeholders are filled: `$ARGUMENTS`, `$N` /
//!    `$ARGUMENTS[N]` (left as written when there's no Nth argument), and
//!    named arguments (empty when missing). `\$1` is a literal `$1`. Then
//!    `${CLAUDE_*}` variables are replaced, including inside inserted
//!    arguments. If no placeholder received an argument, the arguments are
//!    appended as `ARGUMENTS: …`.
//! 3. Each injected command is permission-checked (it never prompts), then
//!    runs in the session's directory through bash, stderr merged into its
//!    output, which replaces the command. The first failure aborts the
//!    whole skill.
//! 4. The model reads the result. Linked files are not inlined: the model
//!    opens them later if it decides to.

use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use crate::exec::CommandStatus;
use crate::exec::{self, Shell};
use crate::parse::{split_args, CommandForm, Skill, SubstKind};
use crate::permission::{self, Rules, Verdict};
use crate::spec;

/// How a skill is being invoked.
#[derive(Debug, Clone)]
pub struct Invocation {
    /// Everything after `/name`.
    pub args: String,
    pub session_id: String,
    /// The skill's folder (absolute).
    pub skill_dir: PathBuf,
    /// Where commands run and `${CLAUDE_PROJECT_DIR}` points (absolute).
    pub project_dir: PathBuf,
    pub effort: Option<String>,
    pub exec: Exec,
    /// Permission rules from your settings (see [`Rules::load`]).
    pub rules: Rules,
    /// Simulate auto mode: unmatched commands don't abort the skill.
    pub auto_mode: bool,
    /// Set it to stop a running command (and everything it started).
    pub cancel: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}

impl Invocation {
    /// A dry run with no permission rules: the common case for previews.
    pub fn new(args: &str, skill_dir: PathBuf, project_dir: PathBuf) -> Self {
        Self {
            args: args.to_string(),
            session_id: "skillsdbg-preview".into(),
            skill_dir,
            project_dir,
            effort: None,
            exec: Exec::DryRun,
            rules: Rules::default(),
            auto_mode: false,
            cancel: None,
        }
    }
}

/// Whether to run the skill's commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exec {
    /// Show where output would go; run nothing.
    DryRun,
    /// Run each command with a timeout.
    Run { timeout: Duration },
}

/// The listing line the agent sees before the skill is loaded.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Listing {
    pub text: String,
    pub chars: usize,
    pub tokens: usize,
    /// Cut at the listing limit.
    pub truncated: bool,
    /// `disable-model-invocation: true`: the model never sees it.
    pub hidden: bool,
    /// No `description`: Claude Code used the body's first line.
    pub description_from_body: bool,
}

/// One placeholder the agent processed.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Replacement {
    /// 1-based line in SKILL.md.
    pub line: u32,
    /// The placeholder as written.
    pub text: String,
    /// What it became (the placeholder itself when it stays as written).
    pub value: String,
    #[serde(flatten)]
    pub kind: SubstKind,
    /// Got an argument (or is named, which counts even when empty). An
    /// indexed placeholder with no argument at its position doesn't, and
    /// stays as written.
    pub received: bool,
    /// Inside an injected command.
    pub in_command: bool,
    /// Where `value` is in the output text, in UTF-16 code units (JavaScript
    /// string indexes). Absent for placeholders inside commands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_range: Option<[usize; 2]>,
    /// Byte range of `value` in [`Rendered::output`] (not for command text).
    #[serde(skip)]
    pub at: Option<(usize, usize)>,
}

/// One injected command.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct CommandRun {
    /// 1-based line in SKILL.md.
    pub line: u32,
    pub form: CommandForm,
    /// After substitution: what the shell runs.
    pub command: String,
    #[serde(flatten)]
    pub status: CommandStatus,
    /// The permission check's answer.
    pub permission: Verdict,
    /// stdout and stderr together, as the model would read them.
    pub output: String,
    /// The output was cut at 1 MiB (absent when false).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    /// This command is why the agent aborts the skill (it failed, or the
    /// permission check stopped it).
    pub aborts: bool,
    /// Where its output (or the not-run marker) is in the output text, in
    /// UTF-16 code units.
    pub output_range: [usize; 2],
    /// Byte range in [`Rendered::output`] of the output (or placeholder).
    #[serde(skip)]
    pub at: (usize, usize),
}

impl CommandRun {
    /// Whether this command makes the agent abort the skill.
    pub fn aborts(&self, shell: Shell, auto_mode: bool) -> bool {
        self.status.fails_in(&self.command, shell) || self.permission.aborts(auto_mode)
    }
}

/// A command about to run, for [`Hooks::before`].
#[derive(Debug, Clone)]
pub struct PendingCommand {
    /// 0-based index among the skill's commands.
    pub index: usize,
    /// 1-based line in SKILL.md.
    pub line: u32,
    pub form: CommandForm,
    /// After substitution.
    pub command: String,
    pub permission: Verdict,
}

/// Callbacks around each command (breakpoints, live output).
pub trait Hooks {
    /// Before a command runs: return `false` to skip it.
    fn before(&mut self, _cmd: &PendingCommand) -> bool {
        true
    }
    /// After a command ran, or was skipped.
    fn after(&mut self, _run: &CommandRun) {}
}

/// A closure is a `before` hook.
impl<F: FnMut(&str) -> bool> Hooks for F {
    fn before(&mut self, cmd: &PendingCommand) -> bool {
        self(&cmd.command)
    }
}

/// A file in the skill's folder the model can open on demand.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Resource {
    /// Relative to the skill folder, with forward slashes.
    pub path: String,
    pub bytes: u64,
    /// `None` for binary or very large files.
    pub tokens: Option<usize>,
    /// Linked or mentioned from SKILL.md, so the model knows it exists.
    pub linked: bool,
}

/// The result of rendering a skill.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Rendered {
    pub listing: Listing,
    pub positional: Vec<String>,
    pub replacements: Vec<Replacement>,
    /// Arguments were given but no placeholder received one, so they were
    /// appended as `ARGUMENTS: …`.
    pub appended_arguments: bool,
    /// The shell that runs (or would run) the commands.
    pub shell: Shell,
    pub commands: Vec<CommandRun>,
    /// The text the model reads when the skill loads.
    pub output: String,
    /// The agent aborts the skill and the model never sees
    /// [`Rendered::output`]. Holds the error the user would see.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aborted: Option<String>,
    pub resources: Vec<Resource>,
}

/// The text placed where a command's output would go in a dry run.
pub fn placeholder(command: &str) -> String {
    format!("[[not run: {command}]]")
}

/// The listing line for a skill.
pub fn listing(skill: &Skill, dir_name: Option<&str>) -> Listing {
    let fm = &skill.frontmatter;
    let name = fm
        .name()
        .or_else(|| dir_name.map(String::from))
        .unwrap_or_default();
    let (mut about, from_body) = match fm.description() {
        Some(d) => (d, false),
        // Claude Code falls back to the first non-empty line of the body.
        None => (
            skill
                .body
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or_default()
                .to_string(),
            true,
        ),
    };
    if let Some(when) = fm.str("when_to_use").filter(|s| !s.trim().is_empty()) {
        about = format!("{} {}", about.trim_end(), when.trim());
    }
    let truncated = about.chars().count() > spec::LISTING_MAX;
    if truncated {
        about = about.chars().take(spec::LISTING_MAX).collect::<String>() + "…";
    }
    let about = about.trim().replace('<', "&lt;").replace('>', "&gt;");
    let text = format!("- {name}: {about}");
    let hidden = fm.bool("disable-model-invocation") == Some(true);
    Listing {
        chars: text.chars().count(),
        tokens: if hidden { 0 } else { spec::tokens(&text) },
        text,
        truncated,
        hidden,
        description_from_body: from_body,
    }
}

/// Render `skill` for `inv`.
pub fn render(skill: &Skill, inv: &Invocation) -> Rendered {
    render_with(skill, inv, &mut |_: &str| true)
}

/// Render `skill` for `inv`, calling `hooks` around each command.
pub fn render_with(skill: &Skill, inv: &Invocation, hooks: &mut dyn Hooks) -> Rendered {
    let positional = split_args(&inv.args);
    let named = skill.frontmatter.list("arguments");
    let allowed_raw = skill.frontmatter.list("allowed-tools");
    let body = &skill.body;
    let shell = exec::pick_shell(skill.frontmatter.str("shell").as_deref());

    let variable = |var: &str| -> Option<String> {
        match var {
            "CLAUDE_SKILL_DIR" => Some(slash(&inv.skill_dir)),
            "CLAUDE_PROJECT_DIR" => Some(slash(&inv.project_dir)),
            "CLAUDE_SESSION_ID" => Some(inv.session_id.clone()),
            "CLAUDE_EFFORT" => Some(inv.effort.clone().unwrap_or_else(|| "medium".into())),
            // Plugin-only or unknown: left as written.
            _ => None,
        }
    };
    // `${CLAUDE_*}` inside an inserted argument is still replaced.
    let expand_vars = |text: &str| -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(i) = rest.find("${CLAUDE_") {
            out.push_str(&rest[..i]);
            let tail = &rest[i..];
            match tail
                .find('}')
                .and_then(|j| variable(&tail[2..j]).map(|v| (j, v)))
            {
                Some((j, v)) => {
                    out.push_str(&v);
                    rest = &tail[j + 1..];
                }
                None => {
                    out.push_str("${");
                    rest = &tail[2..];
                }
            }
        }
        out.push_str(rest);
        out
    };
    // Rules can name `${CLAUDE_SKILL_DIR}` too; match them as the agent does.
    let allowed: Vec<String> = allowed_raw.iter().map(|r| expand_vars(r)).collect();
    // (value, received)
    let value_of = |kind: &SubstKind, text: &str| -> (String, bool) {
        match kind {
            SubstKind::Arguments => (expand_vars(&inv.args), !inv.args.is_empty()),
            SubstKind::Index(n) | SubstKind::Positional(n) => match positional.get(*n) {
                Some(v) => (expand_vars(v), true),
                None => (text.to_string(), false),
            },
            SubstKind::Named(name) => (
                named
                    .iter()
                    .position(|n| n == name)
                    .and_then(|i| positional.get(i))
                    .map(|v| expand_vars(v))
                    .unwrap_or_default(),
                true,
            ),
            SubstKind::Variable(var) => (variable(var).unwrap_or_else(|| text.to_string()), true),
        }
    };

    let mut replacements = Vec::new();
    let mut commands: Vec<CommandRun> = Vec::new();
    let mut output = String::with_capacity(body.len());
    let mut at = 0;
    let mut subs = skill.substitutions.iter().peekable();

    // Substitute `[from, to)` of the body into `out`, recording replacements.
    let mut fill = |from: usize,
                    to: usize,
                    in_command: bool,
                    out: &mut String,
                    reps: &mut Vec<Replacement>| {
        let mut pos = from;
        while let Some(s) = subs.peek() {
            if s.start >= to {
                break;
            }
            let s = subs.next().expect("peeked");
            out.push_str(&body[pos..s.start]);
            if s.escaped {
                // `\$1` → `$1`, nothing filled in.
                out.push_str(&s.text);
            } else {
                let (value, received) = value_of(&s.kind, &s.text);
                let start = out.len();
                out.push_str(&value);
                reps.push(Replacement {
                    line: s.span.line + 1,
                    text: s.text.clone(),
                    output_range: None,
                    at: (!in_command).then_some((start, out.len())),
                    value,
                    kind: s.kind.clone(),
                    received,
                    in_command,
                });
            }
            pos = s.end;
        }
        out.push_str(&body[pos..to]);
    };

    let mut aborted: Option<String> = shell
        .as_ref()
        .err()
        .map(|e| format!("Skill requires bash: {e}"));
    let shell = shell.unwrap_or(Shell::Bash);
    for (index, cmd) in skill.commands.iter().enumerate() {
        fill(at, cmd.start, false, &mut output, &mut replacements);
        let mut command = String::new();
        fill(
            cmd.cmd_start,
            cmd.cmd_end,
            true,
            &mut command,
            &mut replacements,
        );
        let command = command.trim().to_string();
        let verdict = permission::evaluate(&command, &allowed, &inv.rules);
        let pending = PendingCommand {
            index,
            line: cmd.span.line + 1,
            form: cmd.form,
            command: command.clone(),
            permission: verdict.clone(),
        };

        let mut status = CommandStatus::NotRun;
        let mut out_text = String::new();
        let mut truncated = false;
        if aborted.is_none() {
            if verdict.aborts(inv.auto_mode) {
                aborted = Some(permission_message(&command, &verdict));
            } else if let Exec::Run { timeout } = inv.exec {
                if hooks.before(&pending) {
                    let r = exec::run_command_cancellable(
                        &command,
                        &inv.project_dir,
                        shell,
                        timeout,
                        inv.cancel.as_deref(),
                    );
                    status = r.status;
                    out_text = r.output;
                    truncated = r.truncated;
                }
            }
        }
        let start = output.len();
        match status {
            CommandStatus::NotRun => output.push_str(&placeholder(&command)),
            _ => output.push_str(out_text.trim_end()),
        }
        let run = CommandRun {
            line: cmd.span.line + 1,
            form: cmd.form,
            command,
            status,
            permission: verdict,
            output: out_text,
            truncated,
            aborts: false,
            output_range: [0, 0],
            at: (start, output.len()),
        };
        let mut run = run;
        if aborted.is_none() && run.status.fails_in(&run.command, shell) {
            aborted = Some(failure_message(&run));
            run.aborts = true;
        } else if aborted
            .as_deref()
            .is_some_and(|a| a.starts_with("Shell command permission check failed"))
            && !commands.iter().any(|c| c.aborts)
            && matches!(run.status, CommandStatus::NotRun)
            && run.permission.aborts(inv.auto_mode)
        {
            run.aborts = true;
        }
        hooks.after(&run);
        commands.push(run);
        at = cmd.end;
    }
    fill(at, body.len(), false, &mut output, &mut replacements);

    let received_any = replacements
        .iter()
        .any(|r| r.received && !matches!(r.kind, SubstKind::Variable(_)));
    let appended_arguments = !received_any && !inv.args.trim().is_empty();
    let trimmed = output.len() - output.trim_start_matches(['\n', '\r']).len();
    let mut output = output[trimmed..].to_string();
    for r in &mut replacements {
        r.at =
            r.at.map(|(a, b)| (a.saturating_sub(trimmed), b.saturating_sub(trimmed)));
    }
    for c in &mut commands {
        c.at = (
            c.at.0.saturating_sub(trimmed),
            c.at.1.saturating_sub(trimmed),
        );
    }
    if appended_arguments {
        output = format!("{}\n\nARGUMENTS: {}", output.trim_end(), inv.args);
    }
    let utf16 = |byte: usize| output[..byte.min(output.len())].encode_utf16().count();
    for r in &mut replacements {
        r.output_range = r.at.map(|(a, b)| [utf16(a), utf16(b)]);
    }
    for c in &mut commands {
        c.output_range = [utf16(c.at.0), utf16(c.at.1)];
    }

    let dir_name = inv.skill_dir.file_name().and_then(|n| n.to_str());
    Rendered {
        aborted,
        listing: listing(skill, dir_name),
        positional,
        replacements,
        appended_arguments,
        shell,
        commands,
        output,
        resources: resources(skill, &inv.skill_dir),
    }
}

/// The abort message for a failed command (Claude Code's wording, plus the
/// command's output, which its error also includes).
fn failure_message(run: &CommandRun) -> String {
    let detail = match &run.status {
        CommandStatus::TimedOut { ms } => format!("timed out after {} s", ms / 1000),
        CommandStatus::Failed { error } => error.clone(),
        CommandStatus::Ran { exit, .. } => format!("exit {exit}"),
        CommandStatus::NotRun => String::new(),
    };
    format!(
        "Shell command failed for pattern \"{}\" ({detail})",
        run.command
    )
}

fn permission_message(command: &str, verdict: &Verdict) -> String {
    let why = match verdict {
        Verdict::Denied { rule, .. } => format!("a deny rule matches: {rule}"),
        Verdict::Ask { rule, .. } => format!("an ask rule matches ({rule}), and injected commands can't ask"),
        Verdict::NotAllowed { subcommand } => format!(
            "`{subcommand}` isn't allowed by allowed-tools, your permission rules or the read-only set (outside auto mode)"
        ),
        Verdict::Allowed => String::new(),
    };
    format!("Shell command permission check failed for pattern \"{command}\": {why}")
}

/// Files in the skill folder besides SKILL.md.
pub fn resources(skill: &Skill, dir: &Path) -> Vec<Resource> {
    let mut out = Vec::new();
    for path in files(dir) {
        let rel = slash(path.strip_prefix(dir).unwrap_or(&path));
        if rel == "SKILL.md" {
            continue;
        }
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let tokens = read_text(&path, READ_LIMIT).map(|s| spec::tokens(&s));
        let linked = mentioned(skill, &rel);
        out.push(Resource {
            path: rel,
            bytes,
            tokens,
            linked,
        });
    }
    out
}

/// The most skillsdbg reads from any one file.
pub const READ_LIMIT: u64 = 2_000_000;

/// A regular file's text, if it is UTF-8 and at most `limit` bytes. Never
/// blocks on FIFOs or devices, and never reads more than `limit`.
pub fn read_text(path: &Path, limit: u64) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > limit {
        return None;
    }
    let mut buf = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut buf)
        .ok()?;
    if buf.len() as u64 > limit {
        return None;
    }
    String::from_utf8(buf).ok()
}

/// Whether SKILL.md links to or names `rel`.
pub fn mentioned(skill: &Skill, rel: &str) -> bool {
    skill.links.iter().any(|l| l.path == rel)
        || skill.body.contains(rel)
        || Path::new(rel)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .is_some_and(|p| names_dir(&skill.body, &format!("{}/", slash(p))))
}

/// Whether `text` points at directory `dir` itself (`see scripts/`), not
/// just at one file inside it (`scripts/a.py`).
fn names_dir(text: &str, dir: &str) -> bool {
    text.match_indices(dir).any(|(i, _)| {
        !text[i + dir.len()..]
            .starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
    })
}

/// Every regular, non-hidden file under `dir`, sorted. Doesn't follow
/// symlinked directories; includes a symlinked file only if it resolves to a
/// regular file inside `dir`.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let root = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        if out.len() >= 2000 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        // Bound the work per directory, not just the result.
        let mut entries: Vec<_> = entries.flatten().take(5000).collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || name == "node_modules" || name == "__pycache__" {
                continue;
            }
            let Ok(kind) = e.file_type() else { continue };
            let path = e.path();
            if kind.is_dir() {
                if depth < 6 {
                    walk(root, &path, depth + 1, out);
                }
            } else if kind.is_file() {
                if out.len() < 2000 {
                    out.push(path);
                }
            } else if kind.is_symlink() {
                let inside = path
                    .canonicalize()
                    .is_ok_and(|t| t.starts_with(root) && t.is_file());
                if inside && out.len() < 2000 {
                    out.push(path);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(&root, dir, 0, &mut out);
    out
}

/// A path with forward slashes on every OS.
pub fn slash(path: &Path) -> String {
    let s = path.display().to_string();
    if cfg!(windows) {
        s.replace('\\', "/")
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    fn inv(args: &str) -> Invocation {
        Invocation {
            args: args.into(),
            session_id: "sess-1".into(),
            skill_dir: PathBuf::from("/skills/fix"),
            project_dir: PathBuf::from("/proj"),
            effort: None,
            exec: Exec::DryRun,
            rules: Rules::default(),
            auto_mode: false,
            cancel: None,
        }
    }

    #[test]
    fn fills_every_placeholder() {
        let s = parse("---\nname: fix\ndescription: d\narguments: [issue]\n---\nFix $issue ($0, $ARGUMENTS[1], all: $ARGUMENTS) in ${CLAUDE_SKILL_DIR} for ${CLAUDE_SESSION_ID}\n");
        let r = render(&s, &inv("42 \"main branch\""));
        assert_eq!(
            r.output,
            "Fix 42 (42, main branch, all: 42 \"main branch\") in /skills/fix for sess-1\n"
        );
        assert!(!r.appended_arguments);
        assert_eq!(r.replacements.len(), 6);
        assert_eq!(r.replacements[0].line, 6);
        for x in &r.replacements {
            let (a, b) = x.at.unwrap();
            assert_eq!(&r.output[a..b], x.value);
        }
    }

    #[test]
    fn replacement_json_keeps_the_filled_value() {
        let s = parse("---\nname: a\ndescription: d\n---\n$0 and ${CLAUDE_SESSION_ID}\n");
        let r = render(&s, &inv("v1.0"));
        let json = serde_json::to_value(&r.replacements).unwrap();
        assert_eq!(json[0]["value"], "v1.0");
        assert_eq!(json[0]["kind"], "positional");
        assert_eq!(json[0]["arg"], 0);
        assert_eq!(json[1]["value"], "sess-1");
        assert_eq!(json[1]["arg"], "CLAUDE_SESSION_ID");
        // No duplicate keys in the text either.
        let text = serde_json::to_string(&r.replacements[0]).unwrap();
        assert_eq!(text.matches("\"value\"").count(), 1, "{text}");
    }

    /// The documented rules, case by case
    /// (<https://code.claude.com/docs/en/skills#available-string-substitutions>).
    #[test]
    fn substitution_rules_match_the_docs() {
        let render_body = |fm: &str, body: &str, args: &str| {
            let s = parse(&format!("---\nname: a\ndescription: d\n{fm}---\n{body}"));
            render(&s, &inv(args))
        };
        // A missing indexed argument stays as written; a missing named one is empty.
        let r = render_body(
            "arguments: [env, region]\n",
            "$0 $1 / $env $region\n",
            "prod",
        );
        assert_eq!(r.output, "prod $1 / prod \n");
        assert!(!r.appended_arguments);
        // `\$1` is a literal `$1`; `\\$1` keeps both backslashes and expands.
        let r = render_body("", "Price: \\$1.00, raw: \\\\$1\n", "a b");
        assert_eq!(r.output, "Price: $1.00, raw: \\\\b\n");
        // A backslash doesn't stop a variable.
        let r = render_body("", "\\${CLAUDE_SESSION_ID}\n", "");
        assert_eq!(r.output, "\\sess-1\n");
        // Argument text is inserted literally, but variables in it still expand.
        let r = render_body("", "Summarize $0\n", "\"$ARGUMENTS ${CLAUDE_SESSION_ID}\"");
        assert_eq!(r.output, "Summarize $ARGUMENTS sess-1\n");
        // Only a placeholder that receives an argument stops the append.
        let r = render_body("", "Costs $5\n", "one two");
        assert!(r.appended_arguments, "{r:?}");
        assert!(r.output.ends_with("Costs $5\n\nARGUMENTS: one two"));
        let r = render_body("arguments: [x]\n", "Hi $x\n", "");
        assert!(!r.appended_arguments);
    }

    #[test]
    fn ranges_are_utf16_and_the_culprit_is_marked() {
        let s = parse("---\nname: a\ndescription: d\n---\né $0 ok\n");
        let r = render(&s, &inv("x"));
        let [a, b] = r.replacements[0].output_range.unwrap();
        let units: Vec<u16> = r.output.encode_utf16().collect();
        assert_eq!(String::from_utf16(&units[a..b]).unwrap(), "x");
        let s = parse("---\nname: a\ndescription: d\n---\n!`ls`\n!`npm test`\n!`ls`\n");
        let r = render(&s, &inv(""));
        let flags: Vec<bool> = r.commands.iter().map(|c| c.aborts).collect();
        assert_eq!(flags, vec![false, true, false]);
    }

    #[test]
    fn listing_falls_back_to_the_first_line_and_escapes_brackets() {
        let s = parse("---\nname: a\n---\n\n# Do <things>\nmore\n");
        let l = listing(&s, None);
        assert_eq!(l.text, "- a: # Do &lt;things&gt;");
        assert!(l.description_from_body);
        let s = parse("no frontmatter here\n");
        assert_eq!(
            listing(&s, Some("dir-name")).text,
            "- dir-name: no frontmatter here"
        );
    }

    #[test]
    fn allowed_tools_can_name_the_skill_dir() {
        let s = parse("---\nname: a\ndescription: d\nallowed-tools: Bash(${CLAUDE_SKILL_DIR}/scripts/x.sh *)\n---\n!`${CLAUDE_SKILL_DIR}/scripts/x.sh go`\n");
        assert!(
            render(&s, &inv("")).aborted.is_none(),
            "rule and command both expand"
        );
    }

    #[test]
    fn permission_check_aborts_before_running() {
        let s = parse("---\nname: a\ndescription: d\n---\nList: !`ls`\nTest: !`npm test`\n");
        let r = render(&s, &inv(""));
        let why = r.aborted.as_deref().unwrap();
        assert!(
            why.starts_with("Shell command permission check failed for pattern \"npm test\""),
            "{why}"
        );
        let mut auto = inv("");
        auto.auto_mode = true;
        assert!(
            render(&s, &auto).aborted.is_none(),
            "auto mode doesn't abort"
        );
        let mut denied = inv("");
        denied.auto_mode = true;
        denied.rules.deny.push("Bash(ls)".into());
        assert!(render(&s, &denied).aborted.unwrap().contains("deny rule"));
    }

    #[test]
    fn appends_arguments_without_placeholders() {
        let s = parse("---\nname: a\ndescription: d\n---\nDo the thing.\n");
        let r = render(&s, &inv("now please"));
        assert!(r.appended_arguments);
        assert!(r.output.ends_with("Do the thing.\n\nARGUMENTS: now please"));
        assert!(!render(&s, &inv("")).appended_arguments);
    }

    #[test]
    fn dry_run_marks_commands_and_substitutes_inside_them() {
        let s = parse("---\nname: a\ndescription: d\n---\nIssue: !`gh issue view $0`\n");
        let r = render(&s, &inv("7"));
        assert_eq!(r.commands[0].command, "gh issue view 7");
        assert!(r.replacements[0].in_command);
        assert_eq!(r.output, "Issue: [[not run: gh issue view 7]]\n");
    }

    #[cfg(unix)]
    #[test]
    fn runs_commands_in_the_project_dir() {
        let proj = std::env::temp_dir();
        let s = parse("---\nname: a\ndescription: d\nallowed-tools: Bash\n---\nWhere: !`pwd`\n```!\necho one\necho two\n```\nFail: !`exit 3`\n");
        let mut i = inv("");
        i.project_dir = proj.clone();
        i.exec = Exec::Run {
            timeout: Duration::from_secs(5),
        };
        let r = render(&s, &i);
        let pwd = r.commands[0].output.trim();
        assert_eq!(
            std::fs::canonicalize(pwd).unwrap(),
            std::fs::canonicalize(&proj).unwrap()
        );
        assert!(r.output.contains("one\ntwo"));
        let c = &r.commands[1];
        assert_eq!(&r.output[c.at.0..c.at.1], "one\ntwo");
        assert!(r.commands[2].status.fails(&r.commands[2].command));
        assert!(r.aborted.as_deref().unwrap().contains("exit 3"));
    }

    #[cfg(unix)]
    #[test]
    fn stops_after_a_failure_and_honours_breakpoints() {
        let s = parse("---\nname: a\ndescription: d\nallowed-tools: Bash\n---\n!`echo a`\n!`exit 2`\n!`echo c`\n");
        let mut i = inv("");
        i.project_dir = std::env::temp_dir();
        i.exec = Exec::Run {
            timeout: Duration::from_secs(5),
        };
        let r = render(&s, &i);
        assert!(matches!(r.commands[2].status, CommandStatus::NotRun));
        let mut asked = Vec::new();
        let r = render_with(&s, &i, &mut |c: &str| {
            asked.push(c.to_string());
            c != "exit 2"
        });
        assert_eq!(asked, vec!["echo a", "exit 2", "echo c"]);
        assert!(r.aborted.is_none());
        assert!(r.output.contains("[[not run: exit 2]]"));
    }

    #[test]
    fn exit_one_from_search_is_not_failure() {
        let one = CommandStatus::Ran { exit: 1, ms: 0 };
        assert!(!one.fails("grep -c TODO src/*.rs"));
        assert!(!one.fails("git diff --quiet"));
        assert!(!one.fails("git log --oneline | grep fix"));
        assert!(one.fails("npm test"));
        assert!(CommandStatus::Ran { exit: 2, ms: 0 }.fails("grep x"));
    }

    #[cfg(unix)]
    #[test]
    fn times_out() {
        let s = parse("---\nname: a\ndescription: d\nallowed-tools: Bash\n---\n!`sleep 5`\n");
        let mut i = inv("");
        i.exec = Exec::Run {
            timeout: Duration::from_millis(100),
        };
        i.project_dir = std::env::temp_dir();
        let r = render(&s, &i);
        assert!(matches!(
            r.commands[0].status,
            CommandStatus::TimedOut { .. }
        ));
    }

    #[test]
    fn listing_respects_disable_and_when_to_use() {
        let s = parse("---\nname: a\ndescription: Does x.\nwhen_to_use: Use when y.\n---\n");
        let l = listing(&s, None);
        assert_eq!(l.text, "- a: Does x. Use when y.");
        assert!(!l.hidden);
        let s = parse("---\nname: a\ndescription: d\ndisable-model-invocation: true\n---\n");
        let l = listing(&s, None);
        assert!(l.hidden);
        assert_eq!(l.tokens, 0);
    }
}
