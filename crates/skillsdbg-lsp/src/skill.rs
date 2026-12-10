//! SKILL.md language features, as pure functions of a parsed skill and its
//! folder. The server in `lib.rs` only routes requests here.
//!
//! Everything comes from `skillsdbg-core`: spans from `parse`, findings
//! from `check`, field and variable docs from `spec`, the listing line and
//! the folder's files from `render`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use skillsdbg_core::check::{self, Diagnostic as Finding, Severity};
use skillsdbg_core::parse::{
    CommandForm, FrontmatterState, Key, Skill, Span, SubstKind, Substitution,
};
use skillsdbg_core::permission::{self, Rules, Verdict};
use skillsdbg_core::render;
use skillsdbg_core::spec::{self, FieldKind, Origin};
use tower_lsp::lsp_types::{
    CodeAction, CodeActionKind, CompletionItem, CompletionItemKind, CompletionTextEdit, Diagnostic,
    DiagnosticRelatedInformation, DiagnosticSeverity, DiagnosticTag, DocumentSymbol, Documentation,
    Hover, HoverContents, InsertTextFormat, Location, MarkupContent, MarkupKind, NumberOrString,
    Position, Range, SymbolKind, TextEdit, Url, WorkspaceEdit,
};

use crate::text::{byte_col, overlaps, range, utf16_len, Lines};

/// Whether a document should get SKILL.md support: any file named
/// `SKILL.md` (any case), or one whose frontmatter declares both `name` and
/// `description`. `.rtpl` templates never are.
pub fn is_skill_document(uri: &Url, text: &str) -> bool {
    let file = uri.path().rsplit('/').next().unwrap_or("");
    if file.eq_ignore_ascii_case("SKILL.md") {
        return true;
    }
    if file.to_ascii_lowercase().ends_with(".rtpl") {
        return false;
    }
    let skill = skillsdbg_core::parse(text);
    skill.frontmatter.state == FrontmatterState::Ok
        && skill.frontmatter.key("name").is_some()
        && skill.frontmatter.key("description").is_some()
}

/// The skill folder of a document: the parent of a `file:` URI; `None` for
/// unsaved buffers.
pub fn skill_dir(uri: &Url) -> Option<PathBuf> {
    let path = uri.to_file_path().ok()?;
    path.parent().map(Path::to_path_buf)
}

// ---------------------------------------------------------------------------
// Diagnostics

/// An LSP diagnostic for a finding. The advice (`help`) goes on its own
/// line, which VS Code shows under the message in the hover and Problems
/// panel; a finding with a quick fix but no help names the fix instead.
pub fn to_lsp(d: &Finding, dir: Option<&Path>) -> Diagnostic {
    let mut message = d.message.clone();
    if let Some(help) = &d.help {
        message.push_str("\nhelp: ");
        message.push_str(help);
    } else if let Some(fix) = &d.fix {
        message.push_str("\nquick fix: ");
        message.push_str(&fix.title);
    }
    let related = d.file.as_ref().zip(dir).and_then(|(file, dir)| {
        let uri = Url::from_file_path(dir.join(file)).ok()?;
        Some(vec![DiagnosticRelatedInformation {
            location: Location::new(uri, Range::default()),
            message: format!("`{file}`"),
        }])
    });
    Diagnostic {
        range: range(d.span),
        severity: Some(match d.severity {
            Severity::Error => DiagnosticSeverity::ERROR,
            Severity::Warning => DiagnosticSeverity::WARNING,
            Severity::Info => DiagnosticSeverity::INFORMATION,
        }),
        code: Some(NumberOrString::String(d.code.to_string())),
        source: Some("skillsdbg".to_string()),
        message,
        related_information: related,
        // Fields that do nothing render faded.
        tags: matches!(d.code, "unknown-field" | "fork-only-field")
            .then(|| vec![DiagnosticTag::UNNECESSARY]),
        code_description: None,
        data: None,
    }
}

// ---------------------------------------------------------------------------
// Shared helpers

fn within(r: Range, p: Position) -> bool {
    let key = |p: Position| (p.line, p.character);
    key(r.start) <= key(p) && key(p) <= key(r.end)
}

fn at(span: Span, p: Position) -> bool {
    span.contains(p.line, p.character)
}

/// A `${CLAUDE_SKILL_DIR}/path` mention in the body.
#[derive(Debug, Clone)]
struct DirPath {
    rel: String,
    /// The variable, the slash and the path.
    whole: Range,
    /// The path alone.
    rel_range: Range,
}

fn skill_dir_paths(skill: &Skill) -> Vec<DirPath> {
    skill
        .skill_dir_paths()
        .into_iter()
        .map(|(rel, whole, path)| DirPath {
            rel,
            whole: range(whole),
            rel_range: range(path),
        })
        .collect()
}

/// Files in the skill folder, relative, with forward slashes.
fn rel_files(dir: &Path) -> Vec<String> {
    render::files(dir)
        .iter()
        .map(|p| render::slash(p.strip_prefix(dir).unwrap_or(p)))
        .collect()
}

/// A relative path that stays inside the skill folder.
fn inside(rel: &str) -> bool {
    let p = Path::new(rel);
    let mut depth = 0i32;
    for c in p.components() {
        match c {
            std::path::Component::Normal(_) => depth += 1,
            std::path::Component::ParentDir => depth -= 1,
            std::path::Component::CurDir => {}
            _ => return false,
        }
        if depth < 0 {
            return false;
        }
    }
    true
}

fn ordinal(n: usize) -> String {
    const WORDS: &[&str] = &[
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth",
    ];
    WORDS
        .get(n)
        .map_or_else(|| format!("{}th", n + 1), |w| w.to_string())
}

fn skill_name(skill: &Skill, dir: Option<&Path>) -> String {
    skill
        .frontmatter
        .name()
        .or_else(|| {
            dir.and_then(|d| d.file_name())
                .map(|n| n.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "skill".into())
}

fn first_line(command: &str) -> &str {
    command
        .lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
}

fn human_bytes(n: u64) -> String {
    match n {
        n if n < 1024 => format!("{n} B"),
        n if n < 1024 * 1024 => format!("{:.1} KB", n as f64 / 1024.0),
        n => format!("{:.1} MB", n as f64 / (1024.0 * 1024.0)),
    }
}

/// What a file in the skill folder is: exists, size and tokens, or missing.
fn file_info(dir: Option<&Path>, rel: &str) -> String {
    if !inside(rel) {
        return format!("`{rel}` is outside the skill folder: it won't be there once the skill is installed somewhere else.");
    }
    let Some(dir) = dir else {
        return "Save the skill to check this file.".into();
    };
    let path = dir.join(rel);
    if path.is_file() {
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let tokens = (bytes <= 2_000_000)
            .then(|| std::fs::read_to_string(&path).ok())
            .flatten()
            .map(|s| format!(", ~{} tokens", spec::tokens(&s)))
            .unwrap_or_default();
        format!("`{}` ({}{tokens})", path.display(), human_bytes(bytes))
    } else if path.is_dir() {
        format!("`{}` (a folder)", path.display())
    } else {
        let near = check::nearest(rel, &rel_files(dir))
            .map(|n| format!(" Did you mean `{n}`?"))
            .unwrap_or_default();
        format!("**Missing:** `{}` doesn't exist.{near}", path.display())
    }
}

// ---------------------------------------------------------------------------
// Hover

fn markdown(value: String, r: Range) -> Hover {
    Hover {
        contents: HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value,
        }),
        range: Some(r),
    }
}

/// Hover for SKILL.md: frontmatter fields, substitutions, !`commands`,
/// links and `${CLAUDE_SKILL_DIR}/…` paths. `rules` are the permission
/// rules from the user's settings (see [`Rules::load`]), used for the
/// permission verdict on commands.
pub fn hover(skill: &Skill, dir: Option<&Path>, rules: &Rules, pos: Position) -> Option<Hover> {
    // `${CLAUDE_SKILL_DIR}/path`: the path part (the variable has its own hover).
    let paths = skill_dir_paths(skill);
    if let Some(p) = paths.iter().find(|p| within(p.rel_range, pos)) {
        let text = format!(
            "**`${{CLAUDE_SKILL_DIR}}/{}`**\n\n{}",
            p.rel,
            file_info(dir, &p.rel)
        );
        return Some(markdown(text, p.whole));
    }
    if let Some(s) = skill.substitutions.iter().find(|s| at(s.span, pos)) {
        let mut text = substitution_doc(skill, dir, s);
        if let Some(p) = paths.iter().find(|p| p.whole.start == range(s.span).start) {
            text.push_str(&format!("\n\n`{}`: {}", p.rel, file_info(dir, &p.rel)));
        }
        return Some(markdown(text, range(s.span)));
    }
    if let Some(l) = skill.links.iter().find(|l| at(l.span, pos)) {
        let what = if l.image { "Image" } else { "Link" };
        let mut text = format!("**{what} to `{}`**\n\n{}", l.path, file_info(dir, &l.path));
        if !l.image {
            text.push_str(
                "\n\nNot loaded with the skill: the agent reads it only if it decides to open it.",
            );
        }
        return Some(markdown(text, range(l.span)));
    }
    if let Some(c) = skill.commands.iter().find(|c| at(c.span, pos)) {
        return Some(markdown(
            command_doc(skill, &c.command, rules),
            range(c.span),
        ));
    }
    let key = skill
        .frontmatter
        .keys
        .iter()
        .find(|k| at(k.value_span, pos))?;
    Some(markdown(field_doc(skill, dir, key), range(key.span)))
}

/// What a placeholder becomes, following Claude Code's substitution rules:
/// a missing indexed argument stays as written, a missing named one is
/// empty, `\$1` is literal, and `${CLAUDE_*}` is expanded even inside
/// inserted arguments.
fn substitution_doc(skill: &Skill, dir: Option<&Path>, s: &Substitution) -> String {
    let name = skill_name(skill, dir);
    if s.escaped {
        return format!(
            "**`\\{0}`** is literal text: the agent removes the backslash and the model reads `{0}`. No argument goes here.",
            s.text
        );
    }
    let named = skill.frontmatter.list("arguments");
    let hints = skill.frontmatter.argument_names();
    let in_command = skill
        .commands
        .iter()
        .any(|c| s.start >= c.cmd_start && s.end <= c.cmd_end);
    const SPLIT: &str = "Arguments split like a shell: `\"two words\"` is one argument. Argument text goes in as typed, except that `${CLAUDE_…}` variables in it are expanded too.";
    let positional = |n: usize| {
        let mut t = format!(
            "**`{0}`** → the {1} argument after `/{name}`. With fewer arguments it **stays `{0}`** as written.\n\n{SPLIT}\n\nOnly a placeholder that gets an argument stops the agent from appending the arguments at the end as `ARGUMENTS: …`.",
            s.text,
            ordinal(n)
        );
        if let Some(a) = named.get(n) {
            t.push_str(&format!(
                "\n\nDeclared in `arguments:` as `{a}`, so `${a}` is the same value (but empty, not left as written, when missing)."
            ));
        } else if let Some(h) = hints.get(n) {
            t.push_str(&format!("\n\n`argument-hint` calls it `{h}`."));
        }
        t
    };
    let mut text = match &s.kind {
        SubstKind::Arguments => format!(
            "**`$ARGUMENTS`** → everything typed after `/{name}`, as written (empty with no arguments).\n\nWith `/{name} a \"b c\"` it becomes `a \"b c\"`. `${{CLAUDE_…}}` variables in it are expanded too. Because it takes the arguments, they are not appended as `ARGUMENTS: …`."
        ),
        SubstKind::Index(n) | SubstKind::Positional(n) => positional(*n),
        SubstKind::Named(a) => {
            let i = named.iter().position(|x| x == a).unwrap_or(0);
            format!(
                "**`{}`** → the {} argument after `/{name}` (same as `${i}`), named in `arguments:`. **Empty** when there are fewer arguments.\n\n{SPLIT}\n\nA named placeholder always counts as filled, so the arguments are not appended as `ARGUMENTS: …`.",
                s.text,
                ordinal(i)
            )
        }
        SubstKind::Variable(v) => {
            let mut t = match spec::variable(v) {
                Some(doc) => {
                    let mut t = format!("**`${{{v}}}`** → {doc}");
                    if v == "CLAUDE_SKILL_DIR" {
                        if let Some(d) = dir {
                            t.push_str(&format!("\n\nHere: `{}`", render::slash(d)));
                        }
                    }
                    t
                }
                None => format!(
                    "**`${{{v}}}`** isn't filled in by the agent; it stays as written.\n\nKnown: {}",
                    spec::VARIABLES
                        .iter()
                        .map(|(n, _)| format!("`${{{n}}}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            if s.start > 0 && skill.body.as_bytes()[s.start - 1] == b'\\' {
                t.push_str("\n\nA backslash doesn't stop a variable: the backslash stays and the variable is still filled in.");
            }
            t
        }
    };
    if in_command && !matches!(s.kind, SubstKind::Variable(_)) {
        text.push_str(
            "\n\n**Inside a !`command`:** the value is pasted into the shell source before it runs, so input like `$(…)` or a stray quote runs as code, quoted or not.",
        );
    }
    text
}

/// What Claude Code's permission check says about an injected command.
/// Injected commands never prompt: anything but "allowed" aborts the skill
/// (outside auto mode, for a command that is merely not allowed).
fn verdict_doc(verdict: &Verdict) -> String {
    match verdict {
        Verdict::Allowed => "Permission check: **allowed** (by `allowed-tools`, your settings or the read-only commands).".into(),
        Verdict::NotAllowed { subcommand } => format!(
            "Permission check: **not allowed**: `{subcommand}` isn't covered by `allowed-tools`, your settings or the read-only commands. Injected commands never prompt, so this **would abort the skill outside auto mode**. Add `{}` to `allowed-tools` to pre-approve it.",
            check::suggest_allow(subcommand)
        ),
        Verdict::Denied { subcommand, rule } => format!(
            "Permission check: **denied**: `{subcommand}` matches the deny rule `{rule}`, so the agent aborts the skill in every mode."
        ),
        Verdict::Ask { subcommand, rule } => format!(
            "Permission check: **ask**: `{subcommand}` matches the ask rule `{rule}`. Injected commands can't ask, so the agent aborts the skill."
        ),
    }
}

fn command_doc(skill: &Skill, command: &str, rules: &Rules) -> String {
    let fm = &skill.frontmatter;
    let shell = fm.str("shell").unwrap_or_else(|| "bash".into());
    let lang = if shell == "powershell" {
        "powershell"
    } else {
        "bash"
    };
    let allowed = fm.list("allowed-tools");
    let verdict = permission::evaluate(command, &allowed, rules);
    let mut text = format!(
        "**!`command`**: runs in the user's project before the model reads the skill; its output (stdout and stderr together) replaces this text.\n\n```{lang}\n{command}\n```\n\n{}",
        verdict_doc(&verdict)
    );
    if !rules.sources.is_empty() {
        let mut sources = rules.sources.clone();
        sources.dedup();
        text.push_str(&format!(
            "\n\nPermission rules read from {}.",
            sources
                .iter()
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    text.push_str("\n\nIf it fails (a non-zero exit other than exit 1 from search and compare commands like `grep` or `diff`, or no result within the 2-minute timeout), the agent aborts the whole skill.");
    text
}

fn field_doc(skill: &Skill, dir: Option<&Path>, key: &Key) -> String {
    let Some(f) = spec::field(&key.name) else {
        return format!(
            "**`{}`** isn't a skill field; agents ignore it.{}",
            key.name,
            check::near_field(&key.name)
                .map(|n| format!(" Did you mean `{n}`?"))
                .unwrap_or_else(|| " Put your own data under `metadata:`.".into())
        );
    };
    let origin = match f.origin {
        Origin::Standard => "Agent Skills standard",
        Origin::ClaudeCode => "Claude Code only",
    };
    let required = if f.required { "required" } else { "optional" };
    let mut text = format!("**`{}`** · {origin} · {required}\n\n{}", f.name, f.doc);
    let kind = match f.kind {
        FieldKind::String => Some("text".to_string()),
        FieldKind::Bool => Some("`true` or `false`".into()),
        FieldKind::StringOrList => Some("space-separated text or a list".into()),
        FieldKind::List => Some("a list, e.g. `[a, b]`".into()),
        FieldKind::Map => Some("`key: value` pairs".into()),
        FieldKind::Enum(options) => Some(format!(
            "one of {}",
            options
                .iter()
                .map(|o| format!("`{o}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        FieldKind::Any => None,
    };
    if let Some(kind) = kind {
        text.push_str(&format!("\n\nValue: {kind}."));
    }
    match f.name {
        "name" | "description" | "when_to_use" => {
            text.push_str("\n\n---\n\n");
            text.push_str(&listing_doc(skill, dir));
        }
        "allowed-tools" if !skill.commands.is_empty() => {
            let missing = not_preapproved(skill);
            text.push_str(&format!(
                "\n\nPre-approves {} of {} !`commands` (counting the read-only commands Claude Code always allows).",
                skill.commands.len() - missing.len(),
                skill.commands.len()
            ));
            for m in missing {
                text.push_str(&format!("\n- not `{m}`"));
            }
        }
        _ => {}
    }
    text
}

/// For each command `allowed-tools` doesn't pre-approve (ignoring the
/// user's settings, which travel separately from the skill): the first
/// subcommand that isn't allowed.
fn not_preapproved(skill: &Skill) -> Vec<String> {
    let allowed = skill.frontmatter.list("allowed-tools");
    skill
        .commands
        .iter()
        .filter_map(
            |c| match permission::evaluate(&c.command, &allowed, &Rules::default()) {
                Verdict::Allowed => None,
                Verdict::NotAllowed { subcommand }
                | Verdict::Denied { subcommand, .. }
                | Verdict::Ask { subcommand, .. } => Some(subcommand),
            },
        )
        .collect()
}

/// The listing line and what it costs.
fn listing_doc(skill: &Skill, dir: Option<&Path>) -> String {
    let folder = dir.and_then(|d| d.file_name()).and_then(|n| n.to_str());
    let l = render::listing(skill, folder);
    if l.hidden {
        let hint = skill
            .frontmatter
            .argument_hint()
            .map(|h| format!(" {h}"))
            .unwrap_or_default();
        return format!(
            "**The agent never sees this skill**: `disable-model-invocation: true` keeps it out of context (0 tokens). It runs only when you type `/{}{hint}`; the / menu shows:\n\n```text\n{}\n```",
            skill_name(skill, dir),
            l.text
        );
    }
    let cut = if l.truncated {
        format!(", cut at {} characters", spec::LISTING_MAX)
    } else {
        String::new()
    };
    format!(
        "**What the agent sees until the skill runs** (~{} tokens{cut}):\n\n```text\n{}\n```\n\nThe agent sees only this line until the skill runs; it decides from it whether to load the skill.",
        l.tokens, l.text
    )
}

// ---------------------------------------------------------------------------
// Completion

enum Region {
    Frontmatter,
    Body,
    /// A `---` delimiter.
    Delimiter,
}

fn region(skill: &Skill, line: u32) -> Region {
    match skill.frontmatter.state {
        FrontmatterState::Missing => Region::Body,
        FrontmatterState::Unclosed if line == 0 => Region::Delimiter,
        FrontmatterState::Unclosed => Region::Frontmatter,
        _ => {
            let end = skill.frontmatter.span.end_line;
            if line == 0 || line == end {
                Region::Delimiter
            } else if line < end {
                Region::Frontmatter
            } else {
                Region::Body
            }
        }
    }
}

/// `key` of a top-level `key: value` line.
fn top_key(line: &str) -> Option<&str> {
    if line.starts_with([' ', '\t', '-', '#']) {
        return None;
    }
    let (k, _) = line.split_once(':')?;
    let k = k.trim();
    (!k.is_empty()
        && k.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    .then_some(k)
}

fn edit_item(
    label: impl Into<String>,
    kind: CompletionItemKind,
    detail: Option<String>,
    doc: Option<String>,
    new_text: String,
    r: Range,
    snippet: bool,
) -> CompletionItem {
    let label = label.into();
    CompletionItem {
        filter_text: Some(label.clone()),
        label,
        kind: Some(kind),
        detail,
        documentation: doc.map(|d| {
            Documentation::MarkupContent(MarkupContent {
                kind: MarkupKind::Markdown,
                value: d,
            })
        }),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit::new(r, new_text))),
        insert_text_format: Some(if snippet {
            InsertTextFormat::SNIPPET
        } else {
            InsertTextFormat::PLAIN_TEXT
        }),
        ..Default::default()
    }
}

/// Completion for SKILL.md.
pub fn completion(skill: &Skill, dir: Option<&Path>, pos: Position) -> Vec<CompletionItem> {
    let lines = Lines::new(&skill.source);
    let line = lines.line(pos.line);
    let cut = byte_col(line, pos.character);
    let prefix = &line[..cut];
    match region(skill, pos.line) {
        Region::Frontmatter => frontmatter_completion(skill, dir, &lines, pos, line, prefix),
        Region::Body => {
            if skill.frontmatter.state == FrontmatterState::Missing
                && pos.line == 0
                && "---".starts_with(prefix.trim())
            {
                return vec![skeleton(dir, pos)];
            }
            body_completion(skill, dir, pos, line, prefix)
        }
        Region::Delimiter => Vec::new(),
    }
}

/// A whole frontmatter block, for a file that has none.
fn skeleton(dir: Option<&Path>, pos: Position) -> CompletionItem {
    let name = dir
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .filter(|n| spec::valid_name(n))
        .unwrap_or("my-skill");
    edit_item(
        "---",
        CompletionItemKind::SNIPPET,
        Some("SKILL.md frontmatter".into()),
        Some("`name` and `description`, required by the Agent Skills spec.".into()),
        format!("---\nname: ${{1:{name}}}\ndescription: ${{2:What it does}}. Use when ${{3:the user asks to ...}}\n---\n\n$0"),
        Range::new(Position::new(pos.line, 0), pos),
        true,
    )
}

fn frontmatter_completion(
    skill: &Skill,
    dir: Option<&Path>,
    lines: &Lines,
    pos: Position,
    line: &str,
    prefix: &str,
) -> Vec<CompletionItem> {
    let end = match skill.frontmatter.state {
        FrontmatterState::Unclosed => lines.count(),
        _ => skill.frontmatter.span.end_line,
    };
    // Keys on the other lines, and the key owning this line.
    let mut existing = HashSet::new();
    let mut owner = None;
    for n in 1..end {
        if let Some(k) = top_key(lines.line(n)) {
            if n != pos.line {
                existing.insert(k.to_string());
            }
            if n <= pos.line {
                owner = Some(k.to_string());
            }
        }
    }
    let top = !line.starts_with([' ', '\t', '-', '#']);
    if top && !prefix.contains(':') {
        if prefix.trim_start().starts_with('#') {
            return Vec::new();
        }
        let rest_has_colon = line[prefix.len()..].contains(':');
        return key_items(dir, &existing, pos, rest_has_colon);
    }
    let Some(key) = owner else {
        return Vec::new();
    };
    // Where the value starts on this line.
    let value_start = if top {
        prefix.find(':').map_or(0, |i| i + 1)
    } else {
        let t = prefix.trim_start();
        prefix.len() - t.strip_prefix('-').unwrap_or(t).len()
    };
    value_items(skill, dir, &key, pos, prefix, value_start)
}

fn key_items(
    dir: Option<&Path>,
    existing: &HashSet<String>,
    pos: Position,
    rest_has_colon: bool,
) -> Vec<CompletionItem> {
    let r = Range::new(Position::new(pos.line, 0), pos);
    let folder = dir
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .filter(|n| spec::valid_name(n))
        .unwrap_or("my-skill");
    spec::FIELDS
        .iter()
        .filter(|f| f.name != "version" && !existing.contains(f.name))
        .map(|f| {
            let origin = match f.origin {
                Origin::Standard => "Agent Skills standard",
                Origin::ClaudeCode => "Claude Code only",
            };
            let detail = if f.required {
                format!("{origin} · required")
            } else {
                origin.to_string()
            };
            let new_text = if rest_has_colon {
                f.name.to_string()
            } else {
                match (f.name, f.kind) {
                    ("name", _) => format!("name: ${{1:{folder}}}"),
                    ("description", _) => {
                        "description: ${1:What it does}. Use when ${2:the user asks to ...}".into()
                    }
                    (_, FieldKind::Enum(options)) => {
                        format!("{}: ${{1|{}|}}", f.name, options.join(","))
                    }
                    (_, FieldKind::Bool) => format!("{}: ${{1|true,false|}}", f.name),
                    (_, FieldKind::List) => format!("{}: [$1]", f.name),
                    (_, FieldKind::Map) => format!("{}:\n  ${{1:key}}: ${{2:value}}", f.name),
                    _ => format!("{}: $0", f.name),
                }
            };
            let rank = if f.required {
                0
            } else if f.origin == Origin::Standard {
                1
            } else {
                2
            };
            let mut item = edit_item(
                f.name,
                CompletionItemKind::PROPERTY,
                Some(detail),
                Some(f.doc.to_string()),
                new_text,
                r,
                true,
            );
            item.sort_text = Some(format!("{rank}{}", f.name));
            item
        })
        .collect()
}

fn value_items(
    skill: &Skill,
    dir: Option<&Path>,
    key: &str,
    pos: Position,
    prefix: &str,
    value_start: usize,
) -> Vec<CompletionItem> {
    let value = &prefix[value_start.min(prefix.len())..];
    // Inside `Bash(...)`: free text.
    if value.matches('(').count() > value.matches(')').count() {
        return Vec::new();
    }
    let word_start = value
        .rfind([' ', '\t', ',', '[', '"', '\''])
        .map_or(0, |i| i + 1);
    let word_start = value_start + word_start;
    let start = Position::new(pos.line, utf16_len(&prefix[..word_start]));
    let r = Range::new(start, pos);
    // Right after `key:`, put a space before the value.
    let pad = if prefix.ends_with(':') { " " } else { "" };
    let simple = |label: &str, kind: CompletionItemKind, detail: Option<String>| {
        edit_item(label, kind, detail, None, format!("{pad}{label}"), r, false)
    };
    let Some(field) = spec::field(key) else {
        return Vec::new();
    };
    match (key, field.kind) {
        ("allowed-tools" | "disallowed-tools", _) => {
            let listed: HashSet<String> = skill.frontmatter.list(key).into_iter().collect();
            let mut items = Vec::new();
            if key == "allowed-tools" {
                // Exactly what the skill's commands need.
                let mut seen = HashSet::new();
                for sub in not_preapproved(skill) {
                    let entry = check::suggest_allow(&sub);
                    if seen.insert(entry.clone()) {
                        let mut item = edit_item(
                            entry.clone(),
                            CompletionItemKind::SNIPPET,
                            Some(format!("pre-approves `{sub}`")),
                            None,
                            format!("{pad}{entry}"),
                            r,
                            false,
                        );
                        item.sort_text = Some(format!("0{entry}"));
                        items.push(item);
                    }
                }
            }
            let mut bash = edit_item(
                "Bash(…)",
                CompletionItemKind::SNIPPET,
                Some("shell commands starting with a prefix".into()),
                Some("`Bash(git status *)` allows `git status` with any arguments.".into()),
                format!("{pad}Bash(${{1:git status}} *)"),
                r,
                true,
            );
            bash.filter_text = Some("Bash".into());
            bash.sort_text = Some("1Bash(".into());
            items.push(bash);
            for tool in spec::TOOLS.iter().filter(|t| !listed.contains(**t)) {
                let mut item = simple(
                    tool,
                    CompletionItemKind::FUNCTION,
                    Some("built-in tool".into()),
                );
                item.sort_text = Some(format!("2{tool}"));
                items.push(item);
            }
            items
        }
        (_, FieldKind::Enum(options)) => options
            .iter()
            .map(|o| simple(o, CompletionItemKind::ENUM_MEMBER, None))
            .collect(),
        (_, FieldKind::Bool) => ["true", "false"]
            .iter()
            .map(|o| simple(o, CompletionItemKind::VALUE, None))
            .collect(),
        ("name", _) => dir
            .and_then(|d| d.file_name())
            .and_then(|n| n.to_str())
            .filter(|n| spec::valid_name(n))
            .map(|n| {
                vec![simple(
                    n,
                    CompletionItemKind::VALUE,
                    Some("the folder name".into()),
                )]
            })
            .unwrap_or_default(),
        ("agent", _) => ["Explore", "Plan", "general-purpose"]
            .iter()
            .map(|o| simple(o, CompletionItemKind::VALUE, Some("subagent type".into())))
            .collect(),
        _ => Vec::new(),
    }
}

fn body_completion(
    skill: &Skill,
    dir: Option<&Path>,
    pos: Position,
    line: &str,
    prefix: &str,
) -> Vec<CompletionItem> {
    let col = |byte: usize| Position::new(pos.line, utf16_len(&prefix[..byte]));

    // File paths after `${CLAUDE_SKILL_DIR}/`.
    const VAR: &str = "${CLAUDE_SKILL_DIR}/";
    if let Some(i) = prefix.rfind(VAR) {
        let partial = &prefix[i + VAR.len()..];
        if !partial.contains(|c: char| c.is_whitespace() || "`\"')".contains(c)) {
            return file_items(skill, dir, Range::new(col(i + VAR.len()), pos));
        }
    }
    // File paths in a link target.
    if let Some(i) = prefix.rfind("](") {
        let partial = &prefix[i + 2..];
        if !partial.contains(|c: char| c.is_whitespace() || c == ')') && !partial.contains("://") {
            return file_items(skill, dir, Range::new(col(i + 2), pos));
        }
    }
    // `$…` placeholders.
    let Some(dollar) = prefix.rfind('$') else {
        return Vec::new();
    };
    let typed = &prefix[dollar + 1..];
    let braced = typed.starts_with('{');
    let word = typed.strip_prefix('{').unwrap_or(typed);
    if !word
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        || (dollar > 0 && prefix.as_bytes()[dollar - 1] == b'\\')
    {
        return Vec::new();
    }
    // An editor-inserted `}` after the cursor is replaced too.
    let close = braced && line[prefix.len()..].starts_with('}');
    let end = if close {
        Position::new(pos.line, pos.character + 1)
    } else {
        pos
    };
    let r = Range::new(col(dollar), end);
    substitution_items(skill, dir, r)
}

fn substitution_items(skill: &Skill, dir: Option<&Path>, r: Range) -> Vec<CompletionItem> {
    let named = skill.frontmatter.list("arguments");
    let hints = skill.frontmatter.argument_names();
    let name = skill_name(skill, dir);
    let mut items = Vec::new();
    let mut push = |label: String, detail: String, doc: Option<String>, rank: usize| {
        let mut item = edit_item(
            label.clone(),
            CompletionItemKind::VARIABLE,
            Some(detail),
            doc,
            label,
            r,
            false,
        );
        item.sort_text = Some(format!("{rank:03}"));
        items.push(item);
    };
    push(
        "$ARGUMENTS".into(),
        format!("everything after /{name}"),
        Some("Replaced with the whole argument string. If no placeholder receives an argument, the arguments are appended at the end as `ARGUMENTS: …`.".into()),
        0,
    );
    let count = named.len().max(hints.len()).max(2);
    for n in 0..count {
        let alias = named
            .get(n)
            .map(|a| format!(" (`${a}`)"))
            .or_else(|| hints.get(n).map(|h| format!(" ({h})")))
            .unwrap_or_default();
        push(
            format!("${n}"),
            format!("{} argument{alias}", ordinal(n)),
            None,
            1 + n,
        );
    }
    for (i, a) in named.iter().enumerate() {
        push(
            format!("${a}"),
            format!("{} argument (`${i}`)", ordinal(i)),
            Some("Declared in `arguments:`.".into()),
            100 + i,
        );
    }
    for (i, (var, doc)) in spec::VARIABLES.iter().enumerate() {
        let detail = match (*var, dir) {
            ("CLAUDE_SKILL_DIR", Some(d)) => render::slash(d),
            _ => doc
                .split(". ")
                .next()
                .unwrap_or(doc)
                .trim_end_matches('.')
                .to_string(),
        };
        push(
            format!("${{{var}}}"),
            detail,
            Some(doc.to_string()),
            200 + i,
        );
    }
    items
}

fn file_items(skill: &Skill, dir: Option<&Path>, r: Range) -> Vec<CompletionItem> {
    let Some(dir) = dir else {
        return Vec::new();
    };
    render::resources(skill, dir)
        .into_iter()
        .map(|res| {
            let detail = match res.tokens {
                Some(t) => format!("~{t} tokens"),
                None => human_bytes(res.bytes),
            };
            let detail = if res.linked {
                detail
            } else {
                format!("{detail} · not mentioned yet")
            };
            edit_item(
                res.path.clone(),
                CompletionItemKind::FILE,
                Some(detail),
                None,
                res.path,
                r,
                false,
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Go to definition

/// The file a link, `${CLAUDE_SKILL_DIR}/path` or relative path under the
/// cursor points to.
pub fn definition(skill: &Skill, dir: Option<&Path>, pos: Position) -> Option<PathBuf> {
    let dir = dir?;
    let existing = |rel: &str| {
        let p = dir.join(rel);
        (inside(rel) && p.is_file()).then_some(p)
    };
    if let Some(l) = skill.links.iter().find(|l| at(l.span, pos)) {
        return existing(&l.path);
    }
    if let Some(p) = skill_dir_paths(skill).iter().find(|p| within(p.whole, pos)) {
        return existing(&p.rel);
    }
    // A bare relative path, like `scripts/deploy.sh` in prose or a command.
    let lines = Lines::new(&skill.source);
    let line = lines.line(pos.line);
    let cut = byte_col(line, pos.character);
    let stop = |c: char| c.is_whitespace() || "`\"'()[]<>,;|&".contains(c);
    let start = line[..cut].rfind(stop).map_or(0, |i| i + 1);
    let end = line[cut..].find(stop).map_or(line.len(), |i| cut + i);
    let word = line[start..end].trim_end_matches(['.', ':']);
    let word = word.strip_prefix("./").unwrap_or(word);
    if word.is_empty() || word.contains('$') {
        return None;
    }
    existing(word)
}

// ---------------------------------------------------------------------------
// Document symbols

struct Node {
    /// Heading level; 0 for leaves.
    level: usize,
    end_line: u32,
    symbol: DocumentSymbol,
    children: Vec<Node>,
}

impl Node {
    fn into_symbol(self) -> DocumentSymbol {
        let mut s = self.symbol;
        if !self.children.is_empty() {
            s.children = Some(self.children.into_iter().map(Node::into_symbol).collect());
        }
        s
    }
}

fn insert(nodes: &mut Vec<Node>, node: Node) {
    if let Some(last) = nodes.last_mut() {
        let line = node.symbol.range.start.line;
        if last.level > 0 && (node.level == 0 || node.level > last.level) && line <= last.end_line {
            insert(&mut last.children, node);
            return;
        }
    }
    nodes.push(node);
}

#[allow(deprecated)]
fn symbol(
    name: String,
    detail: Option<String>,
    kind: SymbolKind,
    r: Range,
    sel: Range,
) -> DocumentSymbol {
    DocumentSymbol {
        name: if name.trim().is_empty() {
            "(empty)".into()
        } else {
            name
        },
        detail,
        kind,
        tags: None,
        deprecated: None,
        range: r,
        selection_range: sel,
        children: None,
    }
}

fn shorten(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() > max {
        format!("{}…", s.chars().take(max).collect::<String>())
    } else {
        s.to_string()
    }
}

/// The outline: frontmatter fields, headings, and under each heading its
/// !`commands` and links.
pub fn symbols(skill: &Skill) -> Vec<DocumentSymbol> {
    let lines = Lines::new(&skill.source);
    let mut out = Vec::new();

    let fm = &skill.frontmatter;
    if !matches!(
        fm.state,
        FrontmatterState::Missing | FrontmatterState::Unclosed
    ) {
        let children: Vec<DocumentSymbol> = fm
            .keys
            .iter()
            .map(|k| {
                let line = lines.line(k.span.line);
                let value = line.split_once(':').map_or("", |(_, v)| v);
                let detail = shorten(value, 60);
                symbol(
                    k.name.clone(),
                    (!detail.is_empty()).then_some(detail),
                    if spec::field(&k.name).is_some() {
                        SymbolKind::PROPERTY
                    } else {
                        SymbolKind::KEY
                    },
                    range(k.value_span),
                    range(k.span),
                )
            })
            .collect();
        let mut s = symbol(
            "frontmatter".into(),
            fm.name(),
            SymbolKind::MODULE,
            range(fm.span),
            range(Span::line(0, 3)),
        );
        if !children.is_empty() {
            s.children = Some(children);
        }
        out.push(Node {
            level: 0,
            end_line: fm.span.end_line,
            symbol: s,
            children: Vec::new(),
        });
    }

    // Headings outside code fences.
    let last = lines.count().saturating_sub(1);
    let mut headings: Vec<(u32, usize, String)> = Vec::new();
    let mut fence: Option<&str> = None;
    for n in skill.body_line..lines.count() {
        let text = lines.line(n);
        let t = text.trim_start();
        let marker = ["```", "~~~"].into_iter().find(|m| t.starts_with(m));
        match (fence, marker) {
            (None, Some(m)) => {
                fence = Some(m);
                continue;
            }
            (Some(f), Some(m)) if f == m && t.trim_end() == m => {
                fence = None;
                continue;
            }
            (Some(_), _) => continue,
            _ => {}
        }
        if text.len() - t.len() > 3 {
            continue;
        }
        let level = t.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&level) && (t.len() == level || t[level..].starts_with([' ', '\t'])) {
            let title = t[level..].trim().trim_end_matches('#').trim().to_string();
            headings.push((n, level, title));
        }
    }

    // Items in line order: headings, commands, links.
    let mut items: Vec<Node> = Vec::new();
    for (i, (n, level, title)) in headings.iter().enumerate() {
        let end_line = headings[i + 1..]
            .iter()
            .find(|(_, l, _)| l <= level)
            .map_or(last, |(m, _, _)| m.saturating_sub(1).max(*n));
        let end = Position::new(end_line, utf16_len(lines.line(end_line)));
        let sel = Range::new(
            Position::new(*n, 0),
            Position::new(*n, utf16_len(lines.line(*n))),
        );
        items.push(Node {
            level: *level,
            end_line,
            symbol: symbol(
                title.clone(),
                None,
                SymbolKind::STRING,
                Range::new(Position::new(*n, 0), end),
                sel,
            ),
            children: Vec::new(),
        });
    }
    for c in &skill.commands {
        let form = match c.form {
            CommandForm::Inline => "inline command",
            CommandForm::Block => "command block",
        };
        items.push(Node {
            level: 0,
            end_line: c.span.end_line,
            symbol: symbol(
                format!("!`{}`", shorten(first_line(&c.command), 50)),
                Some(form.into()),
                SymbolKind::EVENT,
                range(c.span),
                range(c.span),
            ),
            children: Vec::new(),
        });
    }
    for l in &skill.links {
        items.push(Node {
            level: 0,
            end_line: l.span.end_line,
            symbol: symbol(
                l.path.clone(),
                Some(shorten(&l.text, 40)),
                SymbolKind::FILE,
                range(l.span),
                range(l.target_span),
            ),
            children: Vec::new(),
        });
    }
    items.sort_by_key(|n| {
        (
            n.symbol.range.start.line,
            n.symbol.range.start.character,
            n.level == 0,
        )
    });
    let mut tree: Vec<Node> = out;
    for item in items {
        insert(&mut tree, item);
    }
    tree.into_iter().map(Node::into_symbol).collect()
}

// ---------------------------------------------------------------------------
// Code actions

/// Fixes that change what the skill does rather than repair it: offered,
/// but never applied by "auto fix".
/// Fixes that only repair (a typo'd path, invalid YAML, a wrong type) are
/// safe to apply automatically. Everything else changes what the skill does
/// or allows (pre-approving a command, renaming the skill, escaping a `$0`
/// that may be intentional), so it's offered but never preferred.
const SAFE_REPAIRS: &[&str] = &[
    "broken-link",
    "missing-file",
    "unquoted-brackets",
    "wrong-type",
    "unknown-tool",
    "command-relative-path",
];

/// LSP edits for a core fix (same span convention: 0-based lines, UTF-16
/// columns).
pub fn text_edits(fix: &check::Fix) -> Vec<TextEdit> {
    fix.edits
        .iter()
        .map(|e| TextEdit::new(range(e.span), e.new_text.clone()))
        .collect()
}

/// Quick fixes for the findings that touch `r`: one per finding that has a
/// typed fix in `skillsdbg-core`. Each is the only fix for its finding, so
/// it is preferred, unless applying it is a judgment call.
pub fn code_actions(
    findings: &[Finding],
    dir: Option<&Path>,
    uri: &Url,
    r: Range,
) -> Vec<CodeAction> {
    findings
        .iter()
        .filter(|d| overlaps(range(d.span), r))
        .filter_map(|d| {
            let fix = d.fix.as_ref()?;
            Some(CodeAction {
                title: fix.title.clone(),
                kind: Some(CodeActionKind::QUICKFIX),
                diagnostics: Some(vec![to_lsp(d, dir)]),
                edit: Some(WorkspaceEdit {
                    changes: Some(HashMap::from([(uri.clone(), text_edits(fix))])),
                    ..Default::default()
                }),
                is_preferred: Some(SAFE_REPAIRS.contains(&d.code)),
                ..Default::default()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
