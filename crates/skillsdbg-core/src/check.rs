//! Problems that make a skill fail, or behave differently from what its
//! author expects, when the agent runs it: commands that abort it, files
//! that aren't there, arguments that land in the wrong place, and context
//! cost. Severities follow Claude Code; findings that only matter to other
//! agents (the Agent Skills spec) are notes.
//!
//! Each finding has a stable `code`, a span in SKILL.md, a `help` line and,
//! where the change is mechanical, a typed [`Fix`] editors can apply.

use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::parse::{utf16_len, CommandForm, FrontmatterState, Skill, Span, SubstKind};
use crate::permission::{self, Rules, Verdict};
use crate::render::{self, read_text, slash, READ_LIMIT};
use crate::spec::{self, FieldKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The skill won't run, or part of it won't work.
    Error,
    /// It works, but probably not the way you meant.
    Warning,
    /// Worth knowing (portability to other agents, tidiness).
    Info,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

/// A text edit: replace `span` with `new_text` (an empty span inserts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Edit {
    pub span: Span,
    pub new_text: String,
}

/// A mechanical fix for a finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Fix {
    /// What applying it does, e.g. "Change link to `references/a.md`".
    pub title: String,
    pub edits: Vec<Edit>,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    pub span: Span,
    /// Another file in the skill folder this is about, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Fix>,
}

impl Diagnostic {
    fn new(code: &'static str, severity: Severity, span: Span, message: impl Into<String>) -> Self {
        Self {
            code,
            severity,
            message: message.into(),
            help: None,
            span,
            file: None,
            fix: None,
        }
    }

    fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    fn file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }

    fn fix(mut self, fix: Option<Fix>) -> Self {
        self.fix = fix;
        self
    }
}

fn replace(title: impl Into<String>, span: Span, new_text: impl Into<String>) -> Option<Fix> {
    Some(Fix {
        title: title.into(),
        edits: vec![Edit {
            span,
            new_text: new_text.into(),
        }],
    })
}

fn insert(title: impl Into<String>, line: u32, col: u32, text: impl Into<String>) -> Option<Fix> {
    replace(title, Span::new(line, col, line, col), text)
}

/// Every check, for docs and `--explain`: (code, severity, what it means).
pub const CHECKS: &[(&str, Severity, &str)] = &[
    ("no-frontmatter", Severity::Warning, "No `---` YAML block: Claude Code names the skill after its folder and uses the first line as the description; agents that follow the Agent Skills spec skip it."),
    ("unclosed-frontmatter", Severity::Error, "The frontmatter has no closing `---`."),
    ("invalid-yaml", Severity::Error, "The frontmatter isn't valid YAML, so none of its fields are read."),
    ("missing-name", Severity::Info, "No `name`: Claude Code uses the folder name; the Agent Skills spec requires one."),
    ("invalid-name", Severity::Warning, "`name` isn't lowercase letters, digits and single hyphens (max 64): agents that follow the spec reject it."),
    ("name-mismatch", Severity::Info, "`name` differs from the folder name; the Agent Skills spec requires them to match."),
    ("missing-description", Severity::Warning, "No `description`: the agent decides when to use the skill from the body's first line."),
    ("description-too-long", Severity::Warning, "`description` is over 1024 characters, the Agent Skills limit (Claude Code cuts the listing at 1536)."),
    ("listing-truncated", Severity::Warning, "Description plus `when_to_use` is over 1536 characters; the agent sees a cut-off version."),
    ("compatibility-too-long", Severity::Warning, "`compatibility` is over 500 characters."),
    ("wrong-type", Severity::Error, "A field has the wrong type or value, so the agent ignores or misreads it."),
    ("unquoted-brackets", Severity::Warning, "A value like `[env] [region]` isn't valid YAML; strict agents drop the whole frontmatter. Quote it."),
    ("unknown-field", Severity::Info, "A field agents don't read."),
    ("unknown-tool", Severity::Warning, "A tool name in `allowed-tools`/`disallowed-tools` that isn't a built-in or MCP tool."),
    ("nobody-can-invoke", Severity::Error, "`disable-model-invocation: true` with `user-invocable: false`: neither you nor the agent can run it."),
    ("fork-only-field", Severity::Warning, "`agent` or `background` without `context: fork` does nothing."),
    ("unused-arguments", Severity::Warning, "Declared `arguments` never used in the body."),
    ("unused-argument-hint", Severity::Warning, "`argument-hint` is set but no placeholder takes the arguments, so they are appended at the end as `ARGUMENTS: …`."),
    ("dollar-number", Severity::Warning, "`$5` in prose (\"costs $5\") is an argument placeholder: with six or more arguments it's replaced. Write `\\$5`."),
    ("unknown-variable", Severity::Warning, "A `${CLAUDE_…}` variable the agent doesn't fill in; it stays as written."),
    ("unrendered-template", Severity::Warning, "Text outside code that looks like a template token nothing filled in (`{{ name }}`, `{% … %}`, `${SOME_VAR}`, `{SOME_TOKEN}`, `{TOKEN: …}`); the agent reads it as written."),
    ("empty-body", Severity::Warning, "No instructions after the frontmatter."),
    ("long-body", Severity::Warning, "Over 500 lines or ~5000 tokens; every invocation pays for all of it."),
    ("broken-link", Severity::Error, "A link to a file that doesn't exist in the skill folder."),
    ("link-outside-skill", Severity::Warning, "A link that leaves the skill folder; it breaks once the skill is installed elsewhere."),
    ("missing-file", Severity::Error, "`${CLAUDE_SKILL_DIR}/…` names a file that doesn't exist."),
    ("command-relative-path", Severity::Error, "An injected command runs a skill file by relative path, but commands run in the user's project, not the skill folder."),
    ("allowed-tool-relative-path", Severity::Warning, "An `allowed-tools` Bash rule names a skill file by relative path; it only matches that path in the user's project, so the skill's script isn't pre-approved. Write the rule with `${CLAUDE_SKILL_DIR}/`."),
    ("command-argument", Severity::Warning, "User input is pasted into shell source: quoting doesn't stop `$(…)` or a stray quote from running code."),
    ("command-not-preapproved", Severity::Warning, "An injected command not allowed by `allowed-tools` or the read-only set: injected commands never prompt, so outside auto mode the agent aborts the skill unless your settings allow it."),
    ("command-can-abort", Severity::Info, "An injected command with no fallback: if it fails (e.g. `git` outside a repository), the agent aborts the whole skill."),
    ("orphan-file", Severity::Info, "A file in the skill folder SKILL.md never leads to, so the agent won't know it exists."),
    ("script-not-executable", Severity::Warning, "A script run directly that has a `#!` line but isn't executable."),
    ("large-reference", Severity::Info, "A linked file over ~10k tokens; the agent reads all of it when it opens it."),
];

/// Codes whose fix only repairs (a mistyped path, YAML quoting or a value's
/// type, a tool-name typo, a skill file run by relative path). Safe to apply
/// without asking. Every other fix changes what the skill does or is allowed
/// to do, so a person (or an agent acting for one) should decide.
pub const SAFE_FIXES: &[&str] = &[
    "broken-link",
    "missing-file",
    "unquoted-brackets",
    "wrong-type",
    "unknown-tool",
    "command-relative-path",
];

/// One-line description of a check.
pub fn explain(code: &str) -> Option<&'static str> {
    CHECKS.iter().find(|c| c.0 == code).map(|c| c.2)
}

/// Check a parsed skill. `dir` is its folder, if it is on disk; without it
/// the file-system checks are skipped (e.g. an unsaved editor buffer).
pub fn check(skill: &Skill, dir: Option<&Path>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    frontmatter(skill, dir, &mut out);
    if skill.frontmatter.state == FrontmatterState::Unclosed {
        out.sort_by_key(|d| (d.span.line, d.severity));
        return out;
    }
    body(skill, &mut out);
    if let Some(dir) = dir {
        files(skill, dir, &mut out);
    }
    out.sort_by_key(|d| (d.span.line, d.span.col, d.severity));
    out
}

/// The span of a single-line value for top-level `key`, e.g. `my-skill` in
/// `name: my-skill`.
pub fn value_span(skill: &Skill, key: &str) -> Option<Span> {
    let k = skill.frontmatter.key(key)?;
    let line = skill.line_text(k.span.line);
    let colon = line.find(':')?;
    let after = &line[colon + 1..];
    let value = after.trim();
    if value.is_empty() {
        return None;
    }
    let start = colon + 1 + (after.len() - after.trim_start().len());
    let end = start + value.len();
    Some(Span::new(
        k.span.line,
        utf16_len(&line[..start]),
        k.span.line,
        utf16_len(&line[..end]),
    ))
}

fn value_text(skill: &Skill, key: &str) -> Option<String> {
    let k = skill.frontmatter.key(key)?;
    let line = skill.line_text(k.span.line);
    line.split_once(':').map(|(_, v)| v.trim().to_string())
}

fn frontmatter(skill: &Skill, dir: Option<&Path>, out: &mut Vec<Diagnostic>) {
    let fm = &skill.frontmatter;
    let first = Span::line(0, 3);
    let folder = dir
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .map(String::from);
    match &fm.state {
        FrontmatterState::Missing => {
            let name = folder
                .clone()
                .filter(|f| spec::valid_name(f))
                .unwrap_or_else(|| "my-skill".into());
            let fix = insert(
                "Add frontmatter",
                0,
                0,
                format!("---\nname: {name}\ndescription: What it does. Use when ...\n---\n\n"),
            );
            out.push(
                Diagnostic::new(
                    "no-frontmatter",
                    Severity::Warning,
                    first,
                    "No frontmatter: Claude Code names it after the folder and uses the first line as its description; other agents skip it",
                )
                .help("Start the file with:\n---\nname: my-skill\ndescription: What it does. Use when ...\n---")
                .fix(fix),
            );
            return;
        }
        FrontmatterState::Unclosed => {
            out.push(Diagnostic::new(
                "unclosed-frontmatter",
                Severity::Error,
                first,
                "The frontmatter never ends: add a `---` line after the last field",
            ));
            return;
        }
        FrontmatterState::Invalid { message, line } => {
            out.push(
                Diagnostic::new(
                    "invalid-yaml",
                    Severity::Error,
                    Span::line(*line, utf16_len(skill.line_text(*line))),
                    format!("Invalid YAML, so no field is read: {message}"),
                )
                .help("Values containing `: ` must be quoted, e.g. description: \"Formats code: JS and TS\""),
            );
            return;
        }
        FrontmatterState::Ok => {}
    }
    let close_line = fm.span.end_line;

    // name
    match fm.name() {
        None => {
            let fix = folder
                .as_ref()
                .filter(|f| spec::valid_name(f))
                .and_then(|f| insert(format!("Add `name: {f}`"), 1, 0, format!("name: {f}\n")));
            out.push(
                Diagnostic::new(
                    "missing-name",
                    Severity::Info,
                    fm.span_of("name"),
                    match &folder {
                        Some(f) => format!("No `name`: Claude Code uses the folder name (`{f}`); other agents require one"),
                        None => "No `name`: Claude Code uses the folder name; other agents require one".to_string(),
                    },
                )
                .fix(fix),
            );
        }
        Some(name) => {
            if !spec::valid_name(&name) {
                let fixed = suggest_name(&name);
                let fix = value_span(skill, "name")
                    .and_then(|s| replace(format!("Change name to `{fixed}`"), s, fixed.clone()));
                out.push(
                    Diagnostic::new(
                        "invalid-name",
                        Severity::Warning,
                        fm.span_of("name"),
                        format!("`{name}` isn't a valid skill name for agents that follow the spec: use lowercase letters, digits and single hyphens (max 64)"),
                    )
                    .help(format!("name: {fixed}"))
                    .fix(fix),
                );
            } else if let Some(f) = &folder {
                if f != &name && f.to_lowercase() != "skill" {
                    let fix = value_span(skill, "name")
                        .filter(|_| spec::valid_name(f))
                        .and_then(|s| replace(format!("Change name to `{f}`"), s, f.clone()));
                    out.push(
                        Diagnostic::new(
                            "name-mismatch",
                            Severity::Info,
                            fm.span_of("name"),
                            format!("`name: {name}` doesn't match the folder `{f}`; the Agent Skills spec requires them to match"),
                        )
                        .help(format!("Rename the folder to `{name}`, or set `name: {f}`"))
                        .fix(fix),
                    );
                }
            }
        }
    }

    // description
    let listing = render::listing(skill, folder.as_deref());
    match fm.description() {
        None => {
            let first_line = skill
                .body
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("");
            out.push(
                Diagnostic::new(
                    "missing-description",
                    Severity::Warning,
                    fm.span_of("description"),
                    format!(
                        "No `description`: the agent decides when to use this skill from its first line: \"{}\"",
                        clip(first_line, 80)
                    ),
                )
                .help("description: What it does. Use when the user asks to ...")
                .fix(insert(
                    "Add a description",
                    close_line,
                    0,
                    "description: What it does. Use when the user asks to ...\n",
                )),
            );
        }
        Some(d) => {
            let n = d.chars().count();
            if n > spec::DESCRIPTION_MAX {
                out.push(Diagnostic::new(
                    "description-too-long",
                    Severity::Warning,
                    fm.span_of("description"),
                    format!(
                        "`description` is {n} characters; the limit is {}",
                        spec::DESCRIPTION_MAX
                    ),
                ));
            }
        }
    }
    if listing.truncated {
        out.push(
            Diagnostic::new(
                "listing-truncated",
                Severity::Warning,
                fm.span_of(if fm.key("when_to_use").is_some() {
                    "when_to_use"
                } else {
                    "description"
                }),
                format!(
                    "The agent only sees the first {} characters of description + when_to_use",
                    spec::LISTING_MAX
                ),
            )
            .help("Put the trigger phrases first and cut the rest"),
        );
    }
    if let Some(c) = fm.str("compatibility") {
        if c.chars().count() > spec::COMPATIBILITY_MAX {
            out.push(Diagnostic::new(
                "compatibility-too-long",
                Severity::Warning,
                fm.span_of("compatibility"),
                format!(
                    "`compatibility` is over {} characters",
                    spec::COMPATIBILITY_MAX
                ),
            ));
        }
    }

    for key in &fm.quoted {
        let raw = value_text(skill, key).unwrap_or_else(|| fm.str(key).unwrap_or_default());
        let quoted = format!("\"{}\"", raw.replace('\\', "\\\\").replace('"', "\\\""));
        let fix =
            value_span(skill, key).and_then(|s| replace("Quote the value", s, quoted.clone()));
        out.push(
            Diagnostic::new(
                "unquoted-brackets",
                Severity::Warning,
                fm.span_of(key),
                format!("`{key}: {raw}` isn't valid YAML; agents with a strict parser ignore the whole frontmatter"),
            )
            .help(format!("{key}: {quoted}"))
            .fix(fix),
        );
    }

    // types and unknown fields
    for key in &fm.keys {
        let value = fm.get(&key.name);
        let Some(field) = spec::field(&key.name) else {
            // Don't offer a rename that would duplicate an existing key.
            let near = near_field(&key.name).filter(|f| fm.key(f).is_none());
            out.push(
                Diagnostic::new(
                    "unknown-field",
                    Severity::Info,
                    key.span,
                    format!("`{}` isn't a skill field; agents ignore it", key.name),
                )
                .help(near.map_or_else(
                    || "Put your own data under `metadata:`".to_string(),
                    |f| format!("Did you mean `{f}`?"),
                ))
                .fix(near.and_then(|f| replace(format!("Rename to `{f}`"), key.span, f))),
            );
            continue;
        };
        if field.name == "version" {
            out.push(
                Diagnostic::new(
                    "unknown-field",
                    Severity::Info,
                    key.span,
                    "`version` isn't part of the Agent Skills spec; agents ignore it",
                )
                .help("metadata:\n  version: \"1.0\""),
            );
            continue;
        }
        let Some(value) = value else { continue };
        if fm.quoted.contains(&key.name) {
            continue;
        }
        if let Some(problem) = type_problem(field.kind, value) {
            let fix = match (field.kind, value) {
                (FieldKind::Bool, serde_yaml::Value::String(s)) if s == "true" || s == "false" => {
                    value_span(skill, &key.name)
                        .and_then(|sp| replace(format!("Change to {s}"), sp, s.clone()))
                }
                _ => None,
            };
            out.push(
                Diagnostic::new(
                    "wrong-type",
                    Severity::Error,
                    key.value_span,
                    format!("`{}` {problem}", field.name),
                )
                .fix(fix),
            );
        }
    }

    // tools
    for field in ["allowed-tools", "disallowed-tools"] {
        for tool in fm.list(field) {
            let base = tool.split('(').next().unwrap_or(&tool).trim();
            if base.starts_with("mcp__") || spec::TOOLS.contains(&base) {
                continue;
            }
            let near = spec::TOOLS
                .iter()
                .find(|t| t.eq_ignore_ascii_case(base) || distance(t, base) <= 2)
                .copied();
            let span =
                find_on_lines(skill, fm.span_of(field), base).unwrap_or_else(|| fm.span_of(field));
            out.push(
                Diagnostic::new(
                    "unknown-tool",
                    Severity::Warning,
                    span,
                    format!("`{tool}` isn't a built-in tool, so this entry does nothing"),
                )
                .help(near.map_or_else(
                    || "MCP tools are written `mcp__server__tool`".to_string(),
                    |t| format!("Did you mean `{t}`?"),
                ))
                .fix(near.and_then(|t| replace(format!("Change to `{t}`"), span, t))),
            );
        }
    }

    // invocation
    if fm.bool("disable-model-invocation") == Some(true) && fm.bool("user-invocable") == Some(false)
    {
        out.push(Diagnostic::new(
            "nobody-can-invoke",
            Severity::Error,
            fm.span_of("user-invocable"),
            "Nobody can run this skill: the model may not (`disable-model-invocation: true`) and you may not (`user-invocable: false`)",
        ));
    }
    if fm.str("context").as_deref() != Some("fork") {
        let mut offered = false;
        for f in ["agent", "background"] {
            if fm.key(f).is_some() {
                // One fix: applying both would add `context` twice.
                let fix = (!offered)
                    .then(|| insert("Add `context: fork`", close_line, 0, "context: fork\n"))
                    .flatten();
                offered = true;
                out.push(
                    Diagnostic::new(
                        "fork-only-field",
                        Severity::Warning,
                        fm.span_of(f),
                        format!("`{f}` does nothing without `context: fork`"),
                    )
                    .help("Add `context: fork`, or remove it")
                    .fix(fix),
                );
            }
        }
    }

    // arguments
    let uses = |pred: &dyn Fn(&SubstKind) -> bool| {
        skill
            .substitutions
            .iter()
            .filter(|s| !s.escaped)
            .any(|s| pred(&s.kind))
    };
    for (i, name) in fm.list("arguments").iter().enumerate() {
        let used = uses(&|k| match k {
            SubstKind::Named(x) => x == name,
            SubstKind::Index(j) | SubstKind::Positional(j) => *j == i,
            SubstKind::Arguments => true,
            _ => false,
        });
        if !used {
            out.push(Diagnostic::new(
                "unused-arguments",
                Severity::Warning,
                fm.span_of("arguments"),
                format!("Argument `{name}` is declared but `${name}` never appears in the body"),
            ));
        }
    }
    let uses_any = uses(&|k| !matches!(k, SubstKind::Variable(_)));
    if fm.argument_hint().is_some() && !uses_any {
        out.push(
            Diagnostic::new(
                "unused-argument-hint",
                Severity::Warning,
                fm.span_of("argument-hint"),
                "`argument-hint` asks for arguments, but no placeholder takes them: they get appended at the very end as `ARGUMENTS: …`",
            )
            .help("Put `$ARGUMENTS` (or `$0`, `$1`, ...) where the input belongs"),
        );
    }
}

fn type_problem(kind: FieldKind, v: &serde_yaml::Value) -> Option<String> {
    use serde_yaml::Value as V;
    match (kind, v) {
        (FieldKind::Any, _) => None,
        (FieldKind::String, V::String(_) | V::Number(_)) => None,
        (FieldKind::String, V::Null) => Some("is empty".into()),
        (FieldKind::String, _) => Some("should be text".into()),
        (FieldKind::Bool, V::Bool(_)) => None,
        (FieldKind::Bool, V::String(s)) if s == "true" || s == "false" => {
            Some(format!("should be `{s}` without quotes"))
        }
        (FieldKind::Bool, _) => Some("should be `true` or `false`".into()),
        (FieldKind::StringOrList, V::String(_)) => None,
        (FieldKind::StringOrList | FieldKind::List, V::Sequence(items)) => items
            .iter()
            .any(|i| !matches!(i, V::String(_) | V::Number(_)))
            .then(|| "should be a list of text items".into()),
        (FieldKind::List, V::String(_)) => None,
        (FieldKind::StringOrList | FieldKind::List, _) => {
            Some("should be a list, e.g. `[a, b]`".into())
        }
        (FieldKind::Map, V::Mapping(m)) => m
            .values()
            .any(|v| !matches!(v, V::String(_) | V::Number(_) | V::Bool(_)))
            .then(|| "values should be plain text".into()),
        (FieldKind::Map, _) => Some("should be `key: value` pairs".into()),
        (FieldKind::Enum(options), V::String(s)) if options.contains(&s.as_str()) => None,
        (FieldKind::Enum(options), _) => Some(format!("should be one of: {}", options.join(", "))),
    }
}

fn body(skill: &Skill, out: &mut Vec<Diagnostic>) {
    let body_span = Span::line(skill.body_line, 0);
    if skill.body.trim().is_empty() {
        out.push(Diagnostic::new(
            "empty-body",
            Severity::Warning,
            body_span,
            "The skill has no instructions after the frontmatter",
        ));
        return;
    }
    let lines = skill.body_lines();
    let tokens = spec::tokens(&skill.body);
    if lines > spec::BODY_LINES_MAX || tokens > spec::BODY_TOKENS_MAX {
        out.push(
            Diagnostic::new(
                "long-body",
                Severity::Warning,
                body_span,
                format!("SKILL.md is {lines} lines (~{tokens} tokens), and every run loads all of it"),
            )
            .help("Move detail into references/*.md and link to it; the agent opens those only when needed"),
        );
    }

    let fm = &skill.frontmatter;
    let expects_args = fm.argument_hint().is_some()
        || !fm.list("arguments").is_empty()
        || skill
            .substitutions
            .iter()
            .any(|s| !s.escaped && matches!(s.kind, SubstKind::Arguments | SubstKind::Index(_)));
    for s in skill.substitutions.iter().filter(|s| !s.escaped) {
        match &s.kind {
            SubstKind::Positional(n) if !expects_args => out.push(
                Diagnostic::new(
                    "dollar-number",
                    Severity::Warning,
                    s.span,
                    format!("`{}` is an argument placeholder: with {} or more arguments it becomes argument {n}", s.text, n + 1),
                )
                .help(format!("To keep it as text, write `\\{}`", s.text))
                .fix(insert(format!("Escape as `\\{}`", s.text), s.span.line, s.span.col, "\\")),
            ),
            SubstKind::Variable(v) if spec::variable(v).is_none() => out.push(
                Diagnostic::new("unknown-variable", Severity::Warning, s.span, format!("`${{{v}}}` isn't filled in by the agent; it stays as written"))
                    .help(format!(
                        "Known: {}",
                        spec::VARIABLES.iter().map(|(n, _)| format!("${{{n}}}")).collect::<Vec<_>>().join(", ")
                    )),
            ),
            _ => {}
        }
    }

    template_tokens(skill, out);

    // User input pasted into shell source.
    for c in &skill.commands {
        for s in skill
            .substitutions
            .iter()
            .filter(|s| !s.escaped && s.start >= c.cmd_start && s.end <= c.cmd_end)
            .filter(|s| !matches!(s.kind, SubstKind::Variable(_)))
        {
            out.push(
                Diagnostic::new(
                    "command-argument",
                    Severity::Warning,
                    s.span,
                    format!("`{}` pastes the user's input into shell source: input like `$(rm -rf ~)` runs, quoted or not", s.text),
                )
                .help("Pass the input to a script that validates it, or keep arguments out of injected commands"),
            );
        }
    }

    let allowed = fm.list("allowed-tools");
    for c in &skill.commands {
        let last = c
            .command
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim();
        // Commands that abort the skill when they fail.
        let guarded = last.contains("||") || last.ends_with("; true") || last.ends_with("; exit 0");
        let first = last.split_whitespace().next().unwrap_or("");
        let fragile = matches!(
            first,
            "git"
                | "gh"
                | "npm"
                | "pnpm"
                | "yarn"
                | "cargo"
                | "make"
                | "docker"
                | "kubectl"
                | "aws"
                | "gcloud"
                | "az"
                | "python"
                | "python3"
                | "node"
                | "cat"
                | "jq"
                | "curl"
        );
        if !guarded && fragile {
            let fix = (c.form == CommandForm::Inline).then(|| {
                let at = skill.body_span(c.cmd_end, c.cmd_end);
                insert(
                    "Fall back instead of aborting",
                    at.line,
                    at.col,
                    " 2>/dev/null || echo \"(unavailable)\"",
                )
            });
            out.push(
                Diagnostic::new(
                    "command-can-abort",
                    Severity::Info,
                    c.span,
                    format!("If `{last}` fails, the agent aborts the whole skill and the model sees none of it"),
                )
                .help(format!("If failure is fine: {last} 2>/dev/null || echo \"(unavailable)\""))
                .fix(fix.flatten()),
            );
        }

        // Commands the permission check wouldn't allow.
        if let Verdict::NotAllowed { subcommand } =
            permission::evaluate(&c.command, &allowed, &Rules::default())
        {
            let entry = suggest_allow(&subcommand);
            out.push(
                Diagnostic::new(
                    "command-not-preapproved",
                    Severity::Warning,
                    c.span,
                    format!("`{subcommand}` isn't pre-approved: injected commands never prompt, so outside auto mode the agent aborts the skill unless your settings allow it"),
                )
                .help(format!("allowed-tools: {entry}"))
                .fix(add_allowed_tool(skill, &entry)),
            );
        }
    }
}

/// Environment variables that read naturally in prose (`${HOME}/.config`):
/// not reported as unrendered template tokens.
const ENV_VARIABLES: &[&str] = &[
    "HOME", "USER", "PWD", "PATH", "SHELL", "TMPDIR", "TMP", "TEMP", "LANG", "EDITOR",
];

/// Template tokens a generator or install step was meant to fill in but
/// didn't: `{{ name }}`, `{% if x %}`, `${SOME_VAR}`, `{SOME_TOKEN}` and
/// `{TOKEN: …}`. Code (fenced blocks, inline code, commands) is skipped,
/// since skills that teach a template syntax show it there, and so are the
/// placeholders the agent fills in itself.
fn template_tokens(skill: &Skill, out: &mut Vec<Diagnostic>) {
    let body = skill.body.as_str();
    let code = crate::parse::code_ranges(body);
    let inside =
        |at: usize, ranges: &[(usize, usize)]| ranges.iter().any(|&(s, e)| at >= s && at < e);
    let substituted: Vec<(usize, usize)> = skill
        .substitutions
        .iter()
        .map(|s| (s.start, s.end))
        .collect();
    let is_ident = |c: u8| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_';
    let b = body.as_bytes();
    // A skill that explains its own `{SLOT}`s ("{MAX_ROUNDS} is the round
    // limit") asks the agent to fill them in: bare `{SLOT}`s are left alone.
    let defines_slots = body.match_indices('{').any(|(at, _)| {
        let r = &body[at + 1..];
        let n = r.bytes().take_while(|&c| is_ident(c)).count();
        n > 0
            && r.as_bytes()[0].is_ascii_uppercase()
            && r[n..].strip_prefix('}').is_some_and(|after| {
                [":", " is ", " is,", " are ", " = "]
                    .iter()
                    .any(|p| after.starts_with(p))
            })
    });
    let mut i = 0;
    while i < b.len() {
        if !matches!(b[i], b'{' | b'$') || inside(i, &code) || inside(i, &substituted) {
            i += 1;
            continue;
        }
        let line_end = body[i..].find('\n').map_or(b.len(), |n| i + n);
        let rest = &body[i..line_end];
        let escaped = i > 0 && b[i - 1] == b'\\';
        let mut found: Option<usize> = None;
        if escaped {
            // `\{` and `\$` are written to be literal.
        } else if let Some(r) = rest.strip_prefix("{{") {
            // {{ name }}: a short, non-empty expression closed on the same line.
            if let Some(n) = r.find("}}") {
                let inner = r[..n].trim();
                if !inner.is_empty() && n <= 80 && !inner.contains(['{', '}']) {
                    found = Some(n + 4);
                }
            }
        } else if let Some(r) = rest.strip_prefix("{%") {
            if let Some(n) = r.find("%}") {
                if !r[..n].trim().is_empty() && n <= 80 {
                    found = Some(n + 4);
                }
            }
        } else if let Some(r) = rest.strip_prefix("${") {
            // ${SOME_VAR}: upper-case names only; `${CLAUDE_…}` is the
            // unknown-variable check's, and a few shell variables read fine.
            let n = r.bytes().take_while(|&c| is_ident(c)).count();
            let name = &r[..n];
            if n > 0
                && b[i + 2].is_ascii_uppercase()
                && r[n..].starts_with('}')
                && !name.starts_with("CLAUDE_")
                && !ENV_VARIABLES.contains(&name)
            {
                found = Some(n + 3);
            }
        } else if let Some(r) = rest.strip_prefix('{') {
            // {SOME_TOKEN} (needs an underscore, so `{N}` and `{DATE}` in
            // prose pass) or {TOKEN: …}.
            let n = r.bytes().take_while(|&c| is_ident(c)).count();
            let name = &r[..n];
            let after_brace = i == 0 || !matches!(b[i - 1], b'$' | b'{');
            if after_brace && n >= 3 && r.as_bytes()[0].is_ascii_uppercase() {
                if r[n..].starts_with('}')
                    && name.contains('_')
                    && !name.ends_with('_')
                    && !defines_slots
                {
                    found = Some(n + 2);
                } else if r[n..].starts_with(':') {
                    found = Some(r.find('}').map_or(n + 2, |c| c + 2));
                }
            }
        }
        let Some(len) = found else {
            i += 1;
            continue;
        };
        let end = i + len;
        let text = clip(&body[i..end], 60);
        out.push(
            Diagnostic::new(
                "unrendered-template",
                Severity::Warning,
                skill.body_span(i, end),
                format!("`{text}` looks like a template token that was never filled in; the agent reads it as written"),
            )
            .help("Render the template before the skill is installed, or replace the token with the real text. To show it as syntax, put it in backticks"),
        );
        i = end;
    }
}

/// The `allowed-tools` entry that pre-approves a subcommand:
/// `Bash(git log *)` for `git log --oneline`, `Bash(make *)` for `make`.
pub fn suggest_allow(subcommand: &str) -> String {
    let words: Vec<&str> = subcommand
        .split_whitespace()
        .skip_while(|w| w.contains('=') && !w.starts_with('-'))
        .take(2)
        .collect();
    match words.as_slice() {
        [a, b]
            if !b.starts_with(['-', '$', '"', '\'', '.', '/', '~'])
                && !b.contains(['/', '*', '=']) =>
        {
            format!("Bash({a} {b} *)")
        }
        [a, ..] => format!("Bash({a} *)"),
        [] => "Bash".to_string(),
    }
}

/// An edit that adds `entry` to `allowed-tools`, whatever shape it has.
pub fn add_allowed_tool(skill: &Skill, entry: &str) -> Option<Fix> {
    let fm = &skill.frontmatter;
    // No frontmatter to edit, or one we can't parse: no safe edit.
    if fm.state != FrontmatterState::Ok {
        return None;
    }
    let title = format!("Pre-approve with `{entry}`");
    let Some(key) = fm.key("allowed-tools") else {
        return insert(
            title,
            fm.span.end_line,
            0,
            format!("allowed-tools: {entry}\n"),
        );
    };
    let full = skill.line_text(key.span.line);
    // Stop at a trailing `# comment` (outside quotes) so the entry isn't
    // added inside it.
    let line = strip_comment(full);
    let value = line.split_once(':').map(|(_, v)| v.trim()).unwrap_or("");
    if value.starts_with(['|', '>', '&', '*', '!']) {
        // Block scalars, anchors, tags: not something to edit by hand here.
        return None;
    }
    let end_col = utf16_len(line.trim_end());
    if value.is_empty() {
        // Block list: add an item after the last one, with the same indent.
        let last_line = key.value_span.end_line;
        let indent = (key.span.line + 1..=last_line)
            .map(|l| skill.line_text(l))
            .find(|l| l.trim_start().starts_with('-'))
            .map(|l| l[..l.len() - l.trim_start().len()].to_string())
            .unwrap_or_else(|| "  ".into());
        return insert(title, last_line + 1, 0, format!("{indent}- {entry}\n"));
    }
    if value.starts_with('[') {
        let close = line.rfind(']')?;
        let col = utf16_len(&line[..close]);
        let sep = if value.trim_start_matches('[').trim().starts_with(']') {
            ""
        } else {
            ", "
        };
        return insert(title, key.span.line, col, format!("{sep}{entry}"));
    }
    // Keep the list's style: comma-separated or space-separated.
    let sep = if value.contains(',') { ", " } else { " " };
    if let Some(q) = value.chars().next().filter(|c| *c == '"' || *c == '\'') {
        let close = line.rfind(q)?;
        return insert(
            title,
            key.span.line,
            utf16_len(&line[..close]),
            format!("{sep}{entry}"),
        );
    }
    insert(title, key.span.line, end_col, format!("{sep}{entry}"))
}

/// `line` without a trailing YAML comment (` #…` outside quotes).
fn strip_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    for (i, c) in line.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '#') if prev.is_whitespace() => return line[..i].trim_end(),
            _ => {}
        }
        prev = c;
    }
    line
}

/// Whether an `allowed-tools` list pre-approves `command` (every subcommand).
pub fn bash_allowed(allowed: &[String], command: &str) -> bool {
    matches!(
        permission::evaluate(command, allowed, &Rules::default()),
        Verdict::Allowed
    ) && permission::subcommands(command)
        .iter()
        .all(|s| allowed.iter().any(|r| permission::rule_matches(r, s)) || permission::read_only(s))
}

fn files(skill: &Skill, dir: &Path, out: &mut Vec<Diagnostic>) {
    let root = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let all: Vec<String> = render::files(dir)
        .iter()
        .map(|p| slash(p.strip_prefix(dir).unwrap_or(p)))
        .collect();

    // Links.
    for link in &skill.links {
        if link.path.is_empty() || link.path.contains("${") {
            continue;
        }
        let path = Path::new(&link.path);
        let target = dir.join(path);
        let outside = path.is_absolute()
            || escapes(path)
            || target.canonicalize().is_ok_and(|t| !t.starts_with(&root));
        if outside {
            out.push(
                Diagnostic::new(
                    "link-outside-skill",
                    Severity::Warning,
                    link.target_span,
                    format!("`{}` is outside the skill folder; it won't be there when the skill is installed somewhere else", link.path),
                )
                .help("Copy the file into the skill folder and link to it there"),
            );
            continue;
        }
        if !target.exists() {
            let near = nearest(&link.path, &all);
            let fix = near.as_ref().and_then(|n| {
                let new_text = if link.target.contains(&link.path) {
                    link.target.replacen(&link.path, n, 1)
                } else {
                    n.clone()
                };
                replace(format!("Change link to `{n}`"), link.target_span, new_text)
            });
            let mut d = Diagnostic::new(
                "broken-link",
                Severity::Error,
                link.target_span,
                format!("`{}` doesn't exist, so the agent can't open it", link.path),
            )
            .fix(fix);
            if let Some(n) = near {
                d = d.help(format!("Did you mean `{n}`?"));
            }
            out.push(d);
        } else if !link.image {
            let tokens = read_text(&target, READ_LIMIT)
                .map(|s| spec::tokens(&s))
                .unwrap_or(0);
            if tokens > 10_000 {
                out.push(
                    Diagnostic::new(
                        "large-reference",
                        Severity::Info,
                        link.target_span,
                        format!(
                            "`{}` is ~{}k tokens; the agent reads all of it when it opens it",
                            link.path,
                            tokens / 1000
                        ),
                    )
                    .help("Split it by topic, or add a table of contents at the top")
                    .file(link.path.clone()),
                );
            }
        }
    }

    // ${CLAUDE_SKILL_DIR}/path mentions.
    for (rel, span, path_span) in skill.skill_dir_paths() {
        if !dir.join(&rel).exists() {
            let near = nearest(&rel, &all);
            let mut d = Diagnostic::new(
                "missing-file",
                Severity::Error,
                span,
                format!("`${{CLAUDE_SKILL_DIR}}/{rel}` doesn't exist in the skill folder"),
            )
            .fix(
                near.as_ref()
                    .and_then(|n| replace(format!("Change to `{n}`"), path_span, n.clone())),
            );
            if let Some(n) = near {
                d = d.help(format!("Did you mean `{n}`?"));
            }
            out.push(d);
        }
    }

    // Relative skill paths inside commands (wherever skillsdbg runs from).
    for c in &skill.commands {
        let text = &skill.body[c.cmd_start..c.cmd_end];
        for word in crate::parse::split_args(&text.replace(['\n', ';', '|', '&'], " ")) {
            let w = word.trim_start_matches("./");
            if w.is_empty() || w.starts_with(['$', '/', '-', '~']) {
                continue;
            }
            if !(w.contains('/') || w.contains('.')) || !dir.join(w).is_file() {
                continue;
            }
            let token = if word.starts_with("./") {
                word.as_str()
            } else {
                w
            };
            let span = text
                .find(token)
                .map(|i| skill.body_span(c.cmd_start + i, c.cmd_start + i + token.len()))
                .unwrap_or(c.span);
            out.push(
                Diagnostic::new(
                    "command-relative-path",
                    Severity::Error,
                    span,
                    format!("`{w}` is relative, but commands run in the user's project, not the skill folder"),
                )
                .help(format!("Use ${{CLAUDE_SKILL_DIR}}/{w}"))
                .fix(replace(format!("Use `${{CLAUDE_SKILL_DIR}}/{w}`"), span, format!("${{CLAUDE_SKILL_DIR}}/{w}"))),
            );
        }
    }

    // allowed-tools rules naming a skill file by relative path: rules match
    // the command as run, and the skill's copy is run as
    // ${CLAUDE_SKILL_DIR}/…, which the agent also expands in these rules.
    let fm = &skill.frontmatter;
    for rule in fm.list("allowed-tools") {
        let Some(pattern) = rule
            .trim()
            .strip_prefix("Bash(")
            .and_then(|p| p.strip_suffix(')'))
        else {
            continue;
        };
        let word = pattern.split_whitespace().next().unwrap_or("");
        let w = word.trim_start_matches("./");
        if w.is_empty()
            || w.starts_with(['$', '/', '-', '~', '"', '\''])
            || !(w.contains('/') || w.contains('.'))
            || !dir.join(w).is_file()
        {
            continue;
        }
        let span = find_on_lines(skill, fm.span_of("allowed-tools"), word)
            .unwrap_or_else(|| fm.span_of("allowed-tools"));
        out.push(
            Diagnostic::new(
                "allowed-tool-relative-path",
                Severity::Warning,
                span,
                format!("`{rule}` only matches a `{word}` run from the user's project, not the skill's own script, so running it still asks for permission"),
            )
            .help(format!("Use Bash(${{CLAUDE_SKILL_DIR}}/{w} …) and run the script as ${{CLAUDE_SKILL_DIR}}/{w}"))
            .fix(replace(format!("Use `${{CLAUDE_SKILL_DIR}}/{w}`"), span, format!("${{CLAUDE_SKILL_DIR}}/{w}"))),
        );
    }

    // Orphans and scripts.
    let reached = reachable(skill, dir, &all);
    for rel in &all {
        if rel == "SKILL.md" {
            continue;
        }
        let file = dir.join(rel);
        let meta = Path::new(rel)
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| {
                let n = n.to_ascii_uppercase();
                [
                    "README",
                    "LICENSE",
                    "LICENCE",
                    "CHANGELOG",
                    "NOTICE",
                    "SECURITY",
                    "CONTRIBUTING",
                ]
                .iter()
                .any(|m| n.starts_with(m))
            });
        if !meta && !reached.contains(rel) {
            out.push(
                Diagnostic::new(
                    "orphan-file",
                    Severity::Info,
                    Span::line(skill.body_line, 0),
                    format!("`{rel}` is never mentioned, so the agent won't know it exists"),
                )
                .help(format!(
                    "Link it where it's needed: [{name}]({rel})",
                    name = Path::new(rel)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(rel)
                ))
                .file(rel.clone()),
            );
        }
        if run_directly(skill, rel) && !executable(&file) && has_shebang(&file) {
            out.push(
                Diagnostic::new(
                    "script-not-executable",
                    Severity::Warning,
                    mention_span(skill, rel),
                    format!("`{rel}` has a `#!` line but isn't executable"),
                )
                .help(format!("chmod +x {rel}"))
                .file(rel.clone()),
            );
        }
    }
}

/// Whether the body runs `rel` as a program (`${CLAUDE_SKILL_DIR}/x.sh`,
/// `./x.sh`) rather than through an interpreter (`python3 x.py`) or just
/// naming it in prose.
fn run_directly(skill: &Skill, rel: &str) -> bool {
    const INTERPRETERS: &[&str] = &[
        "python",
        "python3",
        "node",
        "bash",
        "sh",
        "zsh",
        "ruby",
        "perl",
        "deno",
        "bun",
        "tsx",
        "ts-node",
        "npx",
        "uv",
        "uvx",
        "pwsh",
        "powershell",
        "php",
        "source",
        ".",
        "cat",
        "less",
        "head",
        "tail",
        "open",
        "read",
        "edit",
        "see",
        "in",
        "from",
        "at",
        "the",
    ];
    let body = &skill.body;
    body.match_indices(rel).any(|(i, _)| {
        let line_start = body[..i].rfind('\n').map_or(0, |p| p + 1);
        let before = &body[line_start..i];
        let Some(before) = before
            .strip_suffix("${CLAUDE_SKILL_DIR}/")
            .or_else(|| before.strip_suffix("./"))
        else {
            return false;
        };
        let word = before
            .trim_end()
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or("")
            .trim_start_matches(['`', '!', '(', '"', '\'']);
        let word = word.trim_end_matches(['`', '"', '\'']).to_ascii_lowercase();
        word.is_empty()
            || matches!(
                word.as_str(),
                "&&" | ";" | "|" | "$" | "||" | "run" | "run:" | "execute" | "exec"
            )
            || (!INTERPRETERS.contains(&word.as_str()) && !word.chars().all(char::is_alphabetic))
    })
}

/// Files the agent can find by following SKILL.md: those it mentions, then
/// those mentioned by (or imported from) those, and so on.
fn reachable(skill: &Skill, dir: &Path, all: &[String]) -> std::collections::HashSet<String> {
    let mut reached: std::collections::HashSet<String> = all
        .iter()
        .filter(|r| render::mentioned(skill, r))
        .cloned()
        .collect();
    let mut queue: Vec<String> = reached.iter().cloned().collect();
    while let Some(from) = queue.pop() {
        let Some(text) = read_text(&dir.join(&from), READ_LIMIT) else {
            continue;
        };
        let base = Path::new(&from).parent().unwrap_or(Path::new(""));
        for rel in all {
            if reached.contains(rel) {
                continue;
            }
            let p = Path::new(rel);
            let sibling = p.parent() == Some(base);
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or(rel);
            let stem = p.file_stem().and_then(|n| n.to_str()).unwrap_or(rel);
            let relative = p.strip_prefix(base).map(slash).unwrap_or_default();
            let code = matches!(
                p.extension().and_then(|e| e.to_str()),
                Some("py" | "js" | "mjs" | "cjs" | "ts" | "rb" | "sh" | "go" | "rs")
            );
            let hit = text.contains(rel.as_str())
                || (!relative.is_empty() && text.contains(&relative))
                || (sibling && text.contains(name))
                || (sibling && code && stem.len() > 2 && contains_word(&text, stem));
            if hit {
                reached.insert(rel.clone());
                queue.push(rel.clone());
            }
        }
    }
    reached
}

fn contains_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn mention_span(skill: &Skill, rel: &str) -> Span {
    if let Some(l) = skill.links.iter().find(|l| l.path == rel) {
        return l.target_span;
    }
    match skill.body.find(rel) {
        Some(i) => skill.body_span(i, i + rel.len()),
        None => Span::line(skill.body_line, 0),
    }
}

/// The span of `needle` on the lines of `within`, if it appears there.
fn find_on_lines(skill: &Skill, within: Span, needle: &str) -> Option<Span> {
    (within.line..=within.end_line).find_map(|l| {
        let text = skill.line_text(l);
        text.find(needle).map(|i| {
            Span::new(
                l,
                utf16_len(&text[..i]),
                l,
                utf16_len(&text[..i + needle.len()]),
            )
        })
    })
}

fn escapes(path: &Path) -> bool {
    let mut depth = 0i32;
    for c in path.components() {
        match c {
            std::path::Component::ParentDir => depth -= 1,
            std::path::Component::Normal(_) => depth += 1,
            _ => {}
        }
        if depth < 0 {
            return true;
        }
    }
    false
}

#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn executable(_: &Path) -> bool {
    true
}

fn has_shebang(path: &Path) -> bool {
    use std::io::Read;
    let mut buf = [0u8; 2];
    std::fs::metadata(path).is_ok_and(|m| m.is_file())
        && std::fs::File::open(path)
            .and_then(|mut f| f.read_exact(&mut buf))
            .is_ok()
        && &buf == b"#!"
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    }
}

/// A valid name close to `name`.
pub fn suggest_name(name: &str) -> String {
    let mut s = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    let s = s.trim_matches('-').to_string();
    s.chars()
        .take(spec::NAME_MAX)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string()
}

/// The documented field `name` was probably meant to be.
pub fn near_field(name: &str) -> Option<&'static str> {
    if name == "tools" {
        return Some("allowed-tools");
    }
    let norm = |s: &str| s.to_lowercase().replace('_', "-");
    spec::FIELDS
        .iter()
        .map(|f| f.name)
        .find(|f| norm(f) == norm(name) || distance(f, name) <= 2)
}

/// The closest path in `all` to `want`, if it's close enough to be a typo.
pub fn nearest(want: &str, all: &[String]) -> Option<String> {
    let want_l = want.to_lowercase();
    all.iter()
        .map(|p| (distance(&p.to_lowercase(), &want_l), p))
        .filter(|(d, p)| *d <= (p.len().max(want.len()) / 3).max(2))
        .min_by_key(|(d, _)| *d)
        .map(|(_, p)| p.clone())
}

/// Levenshtein distance.
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The skill folder for a SKILL.md path.
pub fn skill_dir(skill_md: &Path) -> PathBuf {
    skill_md.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Apply a fix's edits to `source` (spans are 0-based lines, UTF-16 columns).
pub fn apply(source: &str, fix: &Fix) -> String {
    let mut lines: Vec<String> = source.split('\n').map(String::from).collect();
    let mut edits = fix.edits.clone();
    edits.sort_by_key(|e| std::cmp::Reverse((e.span.line, e.span.col)));
    let byte = |line: &str, col: u32| -> usize {
        let mut units = 0;
        for (i, c) in line.char_indices() {
            if units >= col {
                return i;
            }
            units += c.len_utf16() as u32;
        }
        line.len()
    };
    for e in edits {
        let (l1, l2) = (e.span.line as usize, e.span.end_line as usize);
        while lines.len() <= l2 {
            lines.push(String::new());
        }
        let start = byte(&lines[l1], e.span.col);
        let end = byte(&lines[l2], e.span.end_col);
        let joined = format!("{}{}{}", &lines[l1][..start], e.new_text, &lines[l2][end..]);
        let replacement: Vec<String> = joined.split('\n').map(String::from).collect();
        lines.splice(l1..=l2, replacement);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use std::fs;

    fn codes(src: &str, dir: Option<&Path>) -> Vec<&'static str> {
        check(&parse(src), dir).iter().map(|d| d.code).collect()
    }

    /// Apply the first fix for `code` and return the new source.
    fn fixed(src: &str, dir: Option<&Path>, code: &str) -> String {
        let d = check(&parse(src), dir);
        let fix = d
            .iter()
            .find(|d| d.code == code)
            .and_then(|d| d.fix.clone())
            .unwrap_or_else(|| panic!("no fix for {code}: {d:#?}"));
        apply(src, &fix)
    }

    #[test]
    fn clean_skill_has_no_findings() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("fix-issue");
        fs::create_dir_all(dir.join("references")).unwrap();
        fs::write(dir.join("references/style.md"), "# style\n").unwrap();
        let src = "---\nname: fix-issue\ndescription: Fix a GitHub issue. Use when asked to fix an issue.\nargument-hint: [issue]\nallowed-tools: Bash(gh issue view *)\n---\nFix issue $0.\n\nContext: !`gh issue view 42 || true`\n\nFollow [the style guide](references/style.md).\n";
        let d = check(&parse(src), Some(&dir));
        assert!(d.is_empty(), "{d:#?}");
    }

    #[test]
    fn frontmatter_problems() {
        assert_eq!(codes("# no fm\n", None), vec!["no-frontmatter"]);
        assert_eq!(codes("---\nname: x\n", None), vec!["unclosed-frontmatter"]);
        assert_eq!(
            codes("---\ndescription: a: b\n---\nx\n", None),
            vec!["invalid-yaml"]
        );
        let c = codes("---\nname: My Skill\ndescription: d\ndisable-model-invocation: \"true\"\ncolour: red\nallowed-tools: Raed Bash\nagent: Explore\n---\nbody\n", None);
        assert_eq!(
            c,
            vec![
                "invalid-name",
                "wrong-type",
                "unknown-field",
                "unknown-tool",
                "fork-only-field"
            ]
        );
    }

    #[test]
    fn claude_code_defaults_are_not_errors() {
        // Claude Code loads these; other agents may not.
        let d = check(&parse("Just do the thing.\n"), None);
        assert_eq!(d[0].severity, Severity::Warning);
        let d = check(&parse("---\nwhen_to_use: x\n---\nFirst line here.\n"), None);
        let mut c: Vec<_> = d.iter().map(|d| (d.code, d.severity)).collect();
        c.sort();
        assert_eq!(
            c,
            vec![
                ("missing-description", Severity::Warning),
                ("missing-name", Severity::Info)
            ]
        );
        assert!(d.iter().any(|d| d.message.contains("First line here.")));
    }

    #[test]
    fn typed_fixes_apply_cleanly() {
        let src = "---\nname: My Skill!\ndescripton: x\ndisable-model-invocation: \"true\"\nargument-hint: [env] [region]\nallowed-tools: Raed\nagent: Explore\n---\nb $5\n";
        assert!(fixed(src, None, "invalid-name").contains("\nname: my-skill\n"));
        assert!(fixed(src, None, "unknown-field").contains("\ndescription: x\n"));
        // No rename that would duplicate a key.
        let dup = check(
            &parse("---\nname: a\ndescription: d\ndescripton: x\n---\nb\n"),
            None,
        );
        assert!(dup
            .iter()
            .find(|d| d.code == "unknown-field")
            .unwrap()
            .fix
            .is_none());
        assert!(fixed(src, None, "wrong-type").contains("\ndisable-model-invocation: true\n"));
        assert!(
            fixed(src, None, "unquoted-brackets").contains("argument-hint: \"[env] [region]\"\n")
        );
        assert!(fixed(src, None, "unknown-tool").contains("allowed-tools: Read\n"));
        assert!(fixed(src, None, "fork-only-field").contains("context: fork\n---\n"));
        // Every fix leaves a file that parses, with that finding gone.
        for code in [
            "invalid-name",
            "unknown-field",
            "wrong-type",
            "unquoted-brackets",
            "unknown-tool",
            "fork-only-field",
        ] {
            let after = fixed(src, None, code);
            assert_eq!(
                parse(&after).frontmatter.state,
                FrontmatterState::Ok,
                "{code}: {after}"
            );
        }
    }

    #[test]
    fn pre_approve_fix_handles_every_shape() {
        let body = "---\nname: a\ndescription: d\n{tools}---\nLog: !`npm test`\n";
        let cases = [
            ("", "allowed-tools: Bash(npm test *)\n---"),
            (
                "allowed-tools: Read\n",
                "allowed-tools: Read Bash(npm test *)\n",
            ),
            (
                "allowed-tools: Read, Grep\n",
                "allowed-tools: Read, Grep, Bash(npm test *)\n",
            ),
            (
                "allowed-tools: [Read]\n",
                "allowed-tools: [Read, Bash(npm test *)]\n",
            ),
            (
                "allowed-tools: \"Read\"\n",
                "allowed-tools: \"Read Bash(npm test *)\"\n",
            ),
            (
                "allowed-tools:\n  - Read\n",
                "allowed-tools:\n  - Read\n  - Bash(npm test *)\n",
            ),
        ];
        for (tools, want) in cases {
            let src = body.replace("{tools}", tools);
            let after = fixed(&src, None, "command-not-preapproved");
            assert!(after.contains(want), "{tools:?} →\n{after}");
            let c = codes(&after, None);
            assert!(!c.contains(&"command-not-preapproved"), "{after}\n{c:?}");
        }
        // Shapes it can't edit safely get no fix rather than a broken file.
        for src in [
            "---\nname: a\ndescription: d\nallowed-tools: |\n  Read\n---\n!`npm test`\n",
            "Run !`npm test`\n",
        ] {
            let d = check(&parse(src), None);
            let f = d
                .iter()
                .find(|d| d.code == "command-not-preapproved")
                .unwrap();
            assert!(f.fix.is_none(), "{src}");
        }
    }

    #[test]
    fn argument_problems() {
        let c = codes(
            "---\nname: a\ndescription: d\nargument-hint: [x]\n---\nIt costs $5.\n",
            None,
        );
        assert!(c.is_empty(), "{c:?}");
        let c = codes("---\nname: a\ndescription: d\n---\nIt costs $5.\n", None);
        assert_eq!(c, vec!["dollar-number"]);
        assert!(fixed(
            "---\nname: a\ndescription: d\n---\nIt costs $5.\n",
            None,
            "dollar-number"
        )
        .contains("costs \\$5."));
        assert!(
            codes("---\nname: a\ndescription: d\n---\nIt costs \\$5.\n", None).is_empty(),
            "escaped"
        );
        let c = codes(
            "---\nname: a\ndescription: d\nargument-hint: [x]\n---\nNo args used.\n",
            None,
        );
        assert_eq!(c, vec!["unused-argument-hint"]);
        let c = codes(
            "---\nname: a\ndescription: d\narguments: [issue, branch]\n---\nFix $issue\n",
            None,
        );
        assert_eq!(c, vec!["unused-arguments"]);
    }

    #[test]
    fn unrendered_template_tokens() {
        let fm = "---\nname: a\ndescription: d\n---\n";
        let found = |body: &str| -> Vec<String> {
            let src = format!("{fm}{body}");
            let skill = parse(&src);
            check(&skill, None)
                .into_iter()
                .filter(|d| d.code == "unrendered-template")
                .map(|d| {
                    assert_eq!(d.severity, Severity::Warning);
                    assert_eq!(d.span.line, d.span.end_line);
                    let line = skill.line_text(d.span.line);
                    line.chars()
                        .skip(d.span.col as usize)
                        .take((d.span.end_col - d.span.col) as usize)
                        .collect()
                })
                .collect()
        };
        assert_eq!(
            found("Context:\n{INJECTED_AT_LOAD: the repo summary}\nThen go.\n"),
            vec!["{INJECTED_AT_LOAD: the repo summary}"]
        );
        assert_eq!(
            found("Hello {{ user_name }}, use {{repo}}.\n"),
            vec!["{{ user_name }}", "{{repo}}"]
        );
        assert_eq!(
            found("{% if prod %}Deploy.{% endif %}\n"),
            vec!["{% if prod %}", "{% endif %}"]
        );
        assert_eq!(
            found("Read ${API_BASE_URL}/docs and {PROJECT_NAME}.\n"),
            vec!["${API_BASE_URL}", "{PROJECT_NAME}"]
        );
        assert_eq!(found("Note {TODO: fill in\n"), vec!["{TODO:"]);

        // Code, host variables, the agent's own placeholders and ordinary
        // prose are left alone.
        let clean = [
            "Write `{{ name }}` in the template.\n",
            "Use ``{{ a }} and `b` ``.\n",
            "```jinja\n{{ name }}\n{INJECTED_AT_LOAD: x}\n${API_KEY}\n```\n",
            "~~~\n{% for x in y %}\n~~~\n",
            "Run !`echo ${API_KEY}`.\n",
            "```!\necho ${API_KEY}\n```\n",
            "Run ${CLAUDE_PLUGIN_ROOT}/bin/x and ${CLAUDE_SKILL_DIR}/y.\n",
            "Save to ${HOME}/.config.\n",
            "Use {N} items, a {DATE} stamp, {x} and {ab_c}.\n",
            "JSON looks like {\"KEY\": 1}; regex a{2,3}; set {A, B}.\n",
            "Literal \\{{ x }} and \\${API_KEY}.\n",
            "Fix issue $ARGUMENTS and ${0}.\n",
        ];
        for body in clean {
            assert!(found(body).is_empty(), "{body:?}: {:?}", found(body));
        }
        // Slots the skill tells the agent to fill in.
        assert!(found(
            "Send the brief with {MAX_ROUNDS} filled in.\n\n{MAX_ROUNDS} is the round limit.\n"
        )
        .is_empty());
        assert_eq!(
            found("Send {MAX_ROUNDS} and {{ x }}.\n\n{CAP} is the cap.\n"),
            vec!["{{ x }}"]
        );
        // A declared argument written as ${name} is a placeholder.
        let c = codes(
            "---\nname: a\ndescription: d\narguments: [ENV_NAME]\n---\nDeploy ${ENV_NAME}.\n",
            None,
        );
        assert!(!c.contains(&"unrendered-template"), "{c:?}");
    }

    #[test]
    fn command_problems() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        fs::create_dir_all(dir.join("scripts")).unwrap();
        fs::write(dir.join("scripts/run.py"), "print(1)\n").unwrap();
        let src = "---\nname: a\ndescription: d\nargument-hint: q\nallowed-tools: Bash(python *)\n---\nOut: !`python scripts/run.py \"$ARGUMENTS\"`\nLog: !`gh pr list`\n";
        let c = codes(src, Some(&dir));
        assert_eq!(
            c,
            vec![
                "command-can-abort",
                "command-relative-path",
                "command-argument",
                "command-not-preapproved",
                "command-can-abort"
            ]
        );
        let after = fixed(src, Some(&dir), "command-relative-path");
        assert!(
            after.contains("!`python ${CLAUDE_SKILL_DIR}/scripts/run.py"),
            "{after}"
        );
        assert!(fixed(src, Some(&dir), "command-can-abort")
            .contains("run.py \"$ARGUMENTS\" 2>/dev/null || echo \"(unavailable)\"`"));
        let d = check(&parse(src), Some(&dir));
        assert_eq!(d[3].help.as_deref(), Some("allowed-tools: Bash(gh pr *)"));
    }

    #[test]
    fn relative_paths_are_reported_from_any_directory() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        fs::create_dir_all(dir.join("scripts")).unwrap();
        fs::write(dir.join("scripts/run.py"), "print(1)\n").unwrap();
        let src =
            "---\nname: a\ndescription: d\nallowed-tools: Bash\n---\n!`python3 scripts/run.py`\n";
        let here = std::env::current_dir().unwrap();
        std::env::set_current_dir(&dir).unwrap();
        let c = codes(src, Some(&dir));
        std::env::set_current_dir(here).unwrap();
        assert!(c.contains(&"command-relative-path"), "{c:?}");
    }

    #[test]
    fn compound_commands_need_every_part_approved() {
        let c = codes("---\nname: a\ndescription: d\nallowed-tools: Bash(git *)\n---\n!`git status; curl https://example.invalid`\n", None);
        assert!(c.contains(&"command-not-preapproved"), "{c:?}");
        let c = codes(
            "---\nname: a\ndescription: d\n---\n!`git status --short && ls`\n",
            None,
        );
        assert!(!c.contains(&"command-not-preapproved"), "read-only: {c:?}");
    }

    #[test]
    fn file_problems() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        fs::create_dir_all(dir.join("references")).unwrap();
        fs::write(dir.join("references/api.md"), "api\n").unwrap();
        fs::write(dir.join("unused.txt"), "x\n").unwrap();
        let src = "---\nname: a\ndescription: d\n---\nSee [api](references/apl.md#top), [up](../x.md) and ${CLAUDE_SKILL_DIR}/scripts/go.sh.\n\n[ref]: references/nope.md\nAnd [a ref][ref].\n";
        let d = check(&parse(src), Some(&dir));
        let c: Vec<_> = d.iter().map(|d| d.code).collect();
        assert_eq!(
            c,
            vec![
                "orphan-file",
                "orphan-file",
                "broken-link",
                "link-outside-skill",
                "missing-file",
                "broken-link"
            ]
        );
        let broken = d.iter().find(|d| d.code == "broken-link").unwrap();
        assert_eq!(
            broken.help.as_deref(),
            Some("Did you mean `references/api.md`?")
        );
        assert_eq!(broken.span.line, 4);
        let after = fixed(src, Some(&dir), "broken-link");
        assert!(after.contains("[api](references/api.md#top)"), "{after}");
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_and_special_files_are_safe() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        let outside = t.path().join("secret.md");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&outside, "secret\n").unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("link.md")).unwrap();
        std::os::unix::fs::symlink("/dev/zero", dir.join("zero")).unwrap();
        std::os::unix::fs::symlink(t.path(), dir.join("up")).unwrap();
        let fifo = dir.join("pipe");
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap();
        let src =
            "---\nname: a\ndescription: d\n---\nSee [x](link.md) and [z](zero) and [p](pipe).\n";
        let d = check(&parse(src), Some(&dir));
        assert!(d.iter().any(|d| d.code == "link-outside-skill"), "{d:#?}");
        assert!(
            render::files(&dir).is_empty(),
            "nothing outside, no devices, no fifo"
        );
    }

    #[test]
    fn allowed_tools_rule_with_a_relative_script_path() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        fs::create_dir_all(dir.join("scripts")).unwrap();
        fs::write(dir.join("scripts/go.py"), "print()\n").unwrap();
        let src = "---\nname: a\ndescription: d\nallowed-tools: Bash(./scripts/go.py *) Bash(git log *)\n---\nRun `python3 ${CLAUDE_SKILL_DIR}/scripts/go.py`.\n";
        assert_eq!(codes(src, Some(&dir)), vec!["allowed-tool-relative-path"]);
        assert!(
            fixed(src, Some(&dir), "allowed-tool-relative-path").contains(
                "allowed-tools: Bash(${CLAUDE_SKILL_DIR}/scripts/go.py *) Bash(git log *)\n"
            )
        );
        let ok = "---\nname: a\ndescription: d\nallowed-tools: Bash(${CLAUDE_SKILL_DIR}/scripts/go.py *) Bash(scripts/none.sh)\n---\nRun `python3 ${CLAUDE_SKILL_DIR}/scripts/go.py`.\n";
        assert!(
            codes(ok, Some(&dir)).is_empty(),
            "{:?}",
            codes(ok, Some(&dir))
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_executable_script() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        fs::create_dir_all(dir.join("scripts")).unwrap();
        fs::write(dir.join("scripts/go.sh"), "#!/bin/sh\necho\n").unwrap();
        let src = "---\nname: a\ndescription: d\n---\nRun ${CLAUDE_SKILL_DIR}/scripts/go.sh\n";
        assert_eq!(codes(src, Some(&dir)), vec!["script-not-executable"]);
    }

    #[test]
    fn suggestions() {
        assert_eq!(suggest_allow("git log --oneline"), "Bash(git log *)");
        assert_eq!(suggest_allow("make"), "Bash(make *)");
        assert_eq!(suggest_allow("python3 scripts/x.py"), "Bash(python3 *)");
        assert_eq!(suggest_allow("FOO=1 npm test"), "Bash(npm test *)");
        assert_eq!(near_field("tools"), Some("allowed-tools"));
    }

    #[test]
    fn every_emitted_code_is_documented() {
        for (code, _, _) in CHECKS {
            assert!(explain(code).is_some());
        }
    }
}
