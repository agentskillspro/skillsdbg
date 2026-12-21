//! Parsing a SKILL.md into the parts an agent acts on: the frontmatter, the
//! body, the `$…` substitutions, the !`commands` and the file links.
//!
//! Every part carries a [`Span`] in the original file, so the CLI can print
//! `file:line:col` and the language server can underline the exact text.

use serde::Serialize;

/// A range in the original SKILL.md. Lines are 0-based; columns count UTF-16
/// code units (what editors and the Language Server Protocol use).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, schemars::JsonSchema)]
pub struct Span {
    pub line: u32,
    pub col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

impl Span {
    pub fn new(line: u32, col: u32, end_line: u32, end_col: u32) -> Self {
        Self {
            line,
            col,
            end_line,
            end_col,
        }
    }

    /// The whole of line `line` up to `len` columns.
    pub fn line(line: u32, len: u32) -> Self {
        Self::new(line, 0, line, len)
    }

    /// Whether `(line, col)` falls inside the span (inclusive of its end).
    pub fn contains(&self, line: u32, col: u32) -> bool {
        (line, col) >= (self.line, self.col) && (line, col) <= (self.end_line, self.end_col)
    }
}

/// How the frontmatter block came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrontmatterState {
    /// Parsed.
    Ok,
    /// The file doesn't start with `---`.
    Missing,
    /// No closing `---`.
    Unclosed,
    /// Not valid YAML, or not a mapping.
    Invalid { message: String, line: u32 },
}

/// A top-level key in the frontmatter.
#[derive(Debug, Clone)]
pub struct Key {
    pub name: String,
    /// The key itself.
    pub span: Span,
    /// The key's line, from the key to the end of its (possibly multi-line) value.
    pub value_span: Span,
}

/// The YAML frontmatter.
#[derive(Debug, Clone)]
pub struct Frontmatter {
    pub state: FrontmatterState,
    pub values: serde_yaml::Mapping,
    pub keys: Vec<Key>,
    /// From the opening `---` to the closing one.
    pub span: Span,
    /// Keys whose value only parsed after quoting it, like
    /// `argument-hint: [env] [region]` (valid for agents that read the line
    /// leniently, invalid YAML for the rest).
    pub quoted: Vec<String>,
}

impl Frontmatter {
    fn empty(state: FrontmatterState) -> Self {
        Self {
            state,
            values: serde_yaml::Mapping::new(),
            keys: Vec::new(),
            span: Span::default(),
            quoted: Vec::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&serde_yaml::Value> {
        self.values.get(key)
    }

    /// A string field (numbers and bools are stringified, as YAML users expect).
    pub fn str(&self, key: &str) -> Option<String> {
        match self.get(key)? {
            serde_yaml::Value::String(s) => Some(s.clone()),
            serde_yaml::Value::Number(n) => Some(n.to_string()),
            serde_yaml::Value::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }

    pub fn bool(&self, key: &str) -> Option<bool> {
        match self.get(key)? {
            serde_yaml::Value::Bool(b) => Some(*b),
            serde_yaml::Value::String(s) if s == "true" => Some(true),
            serde_yaml::Value::String(s) if s == "false" => Some(false),
            _ => None,
        }
    }

    /// A list field written either as a YAML list or as one string of
    /// space- or comma-separated items (`Bash(git add *) Read`).
    pub fn list(&self, key: &str) -> Vec<String> {
        match self.get(key) {
            Some(serde_yaml::Value::Sequence(items)) => items
                .iter()
                .filter_map(|v| match v {
                    serde_yaml::Value::String(s) => Some(s.trim().to_string()),
                    serde_yaml::Value::Number(n) => Some(n.to_string()),
                    _ => None,
                })
                .filter(|s| !s.is_empty())
                .collect(),
            Some(serde_yaml::Value::String(s)) => split_items(s),
            _ => Vec::new(),
        }
    }

    pub fn key(&self, name: &str) -> Option<&Key> {
        self.keys.iter().find(|k| k.name == name)
    }

    /// Where to point at for a problem with `name`: the key if present,
    /// else the whole block.
    pub fn span_of(&self, name: &str) -> Span {
        self.key(name).map(|k| k.value_span).unwrap_or(self.span)
    }

    /// The argument hint as written, whether it parsed as text or as a
    /// YAML list (`argument-hint: [issue]`).
    pub fn argument_hint(&self) -> Option<String> {
        match self.get("argument-hint")? {
            serde_yaml::Value::Sequence(items) => Some(format!(
                "[{}]",
                items
                    .iter()
                    .filter_map(|v| v
                        .as_str()
                        .map(String::from)
                        .or_else(|| v.as_i64().map(|n| n.to_string())))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            _ => self.str("argument-hint"),
        }
        .filter(|s| !s.trim().is_empty())
    }

    /// The names in `argument-hint` (`[env] [region]` → `env`, `region`).
    pub fn argument_names(&self) -> Vec<String> {
        self.argument_hint()
            .map(|h| {
                h.split(|c: char| c.is_whitespace() || c == ',')
                    .map(|w| w.trim_matches(|c| c == '[' || c == ']' || c == '<' || c == '>'))
                    .filter(|w| !w.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn name(&self) -> Option<String> {
        self.str("name").filter(|s| !s.trim().is_empty())
    }

    pub fn description(&self) -> Option<String> {
        self.str("description").filter(|s| !s.trim().is_empty())
    }
}

/// Split `Bash(git add *), Read Grep` into items, keeping parentheses whole.
pub fn split_items(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0u32;
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(c);
            }
            c if depth == 0 && (c.is_whitespace() || c == ',') => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                }
                cur.clear();
            }
            c => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// What a `$…` placeholder stands for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", content = "arg", rename_all = "snake_case")]
pub enum SubstKind {
    /// `$ARGUMENTS`: everything after the /command.
    Arguments,
    /// `$ARGUMENTS[n]`: the n-th argument (0-based).
    Index(usize),
    /// `$n`: shorthand for `$ARGUMENTS[n]`.
    Positional(usize),
    /// `$name` / `${name}`, declared in `arguments:`.
    Named(String),
    /// `${CLAUDE_…}`.
    Variable(String),
}

/// A placeholder in the body.
#[derive(Debug, Clone)]
pub struct Substitution {
    pub kind: SubstKind,
    /// The text as written, e.g. `$ARGUMENTS[1]`.
    pub text: String,
    pub span: Span,
    /// Byte range in [`Skill::body`] (including the backslash when escaped).
    pub start: usize,
    pub end: usize,
    /// Written `\$1`: the agent removes the backslash and leaves `$1` as text.
    pub escaped: bool,
}

/// How a dynamic-context command is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommandForm {
    /// `` !`git status` ``
    Inline,
    /// A ```` ```! ```` fenced block.
    Block,
}

/// A command the agent runs before the skill reaches the model; its output
/// replaces the command in the text.
#[derive(Debug, Clone)]
pub struct Command {
    pub form: CommandForm,
    /// The shell command (for blocks, the whole script).
    pub command: String,
    pub span: Span,
    /// Byte range in [`Skill::body`] of the whole construct.
    pub start: usize,
    pub end: usize,
    /// Byte range in [`Skill::body`] of the command text alone.
    pub cmd_start: usize,
    pub cmd_end: usize,
}

/// A markdown link to a local file.
#[derive(Debug, Clone)]
pub struct Link {
    pub text: String,
    /// The target as written.
    pub target: String,
    /// The file path part (no `#anchor`, `?query` or title; `%20` decoded).
    pub path: String,
    pub span: Span,
    /// Span of the target alone, for go-to-definition and completion.
    pub target_span: Span,
    pub image: bool,
}

/// A parsed SKILL.md.
#[derive(Debug, Clone)]
pub struct Skill {
    pub source: String,
    pub frontmatter: Frontmatter,
    /// Everything after the frontmatter (the whole file if it has none).
    pub body: String,
    /// 0-based line of the file where [`Skill::body`] starts.
    pub body_line: u32,
    pub substitutions: Vec<Substitution>,
    pub commands: Vec<Command>,
    pub links: Vec<Link>,
}

impl Skill {
    pub fn body_lines(&self) -> usize {
        self.body.lines().count()
    }

    /// Byte range in [`Skill::body`] → span in the file.
    pub fn body_span(&self, start: usize, end: usize) -> Span {
        self.span(&LineIndex::new(&self.body), start, end)
    }

    /// Line `line` (0-based) of the original file, without its line ending.
    pub fn line_text(&self, line: u32) -> &str {
        self.source.lines().nth(line as usize).unwrap_or("")
    }

    /// `${CLAUDE_SKILL_DIR}/path` mentions: (path, span of the whole
    /// mention, span of the path alone).
    pub fn skill_dir_paths(&self) -> Vec<(String, Span, Span)> {
        let mut out = Vec::new();
        for s in &self.substitutions {
            if s.kind != SubstKind::Variable("CLAUDE_SKILL_DIR".into()) {
                continue;
            }
            let Some(rest) = self.body[s.end..].strip_prefix('/') else {
                continue;
            };
            let rel: String = rest
                .chars()
                .take_while(|c| {
                    !c.is_whitespace()
                        && !matches!(
                            c,
                            '`' | '"' | '\'' | ')' | ';' | '|' | '&' | '>' | '<' | ','
                        )
                })
                .collect();
            let rel = rel.trim_end_matches(['.', ':']).to_string();
            if rel.is_empty() || rel.contains('*') || rel.contains('$') {
                continue;
            }
            let path_start = s.end + 1;
            let path_end = path_start + rel.len();
            out.push((
                rel,
                self.body_span(s.start, path_end),
                self.body_span(path_start, path_end),
            ));
        }
        out
    }

    /// Byte offset in the body → span in the file.
    fn span(&self, lines: &LineIndex, start: usize, end: usize) -> Span {
        let (l1, c1) = lines.pos(&self.body, start);
        let (l2, c2) = lines.pos(&self.body, end);
        Span::new(self.body_line + l1, c1, self.body_line + l2, c2)
    }
}

/// Parse a SKILL.md. Never fails: problems are recorded in
/// [`Frontmatter::state`] and reported by the checks.
pub fn parse(source: &str) -> Skill {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let (frontmatter, body, body_line) = split_frontmatter(source);
    let mut skill = Skill {
        source: source.to_string(),
        frontmatter,
        body,
        body_line,
        substitutions: Vec::new(),
        commands: Vec::new(),
        links: Vec::new(),
    };
    let lines = LineIndex::new(&skill.body);
    let named = skill.frontmatter.list("arguments");
    let fences = fenced_ranges(&skill.body);

    skill.commands = find_commands(&skill.body, &fences)
        .into_iter()
        .map(|(form, start, end, cmd_start, cmd_end)| Command {
            form,
            command: skill.body[cmd_start..cmd_end].trim().to_string(),
            span: skill.span(&lines, start, end),
            start,
            end,
            cmd_start,
            cmd_end,
        })
        .collect();
    skill.substitutions = find_substitutions(&skill.body, &named)
        .into_iter()
        .map(|(kind, start, end, escaped)| Substitution {
            kind,
            text: skill.body[start + usize::from(escaped)..end].to_string(),
            span: skill.span(&lines, start, end),
            start,
            end,
            escaped,
        })
        .collect();
    skill.links = find_links(&skill.body, &fences)
        .into_iter()
        .map(|l| Link {
            span: skill.span(&lines, l.start, l.end),
            target_span: skill.span(&lines, l.target_start, l.target_end),
            text: l.text,
            path: link_path(if l.decoded.is_empty() {
                &l.target
            } else {
                &l.decoded
            }),
            target: l.target,
            image: l.image,
        })
        .collect();
    skill
}

fn split_frontmatter(source: &str) -> (Frontmatter, String, u32) {
    let lines: Vec<&str> = source.split('\n').collect();
    if lines.first().map(|l| l.trim_end()) != Some("---") {
        return (
            Frontmatter::empty(FrontmatterState::Missing),
            source.to_string(),
            0,
        );
    }
    let Some(close) = lines
        .iter()
        .skip(1)
        .position(|l| l.trim_end() == "---")
        .map(|i| i + 1)
    else {
        return (
            Frontmatter::empty(FrontmatterState::Unclosed),
            String::new(),
            lines.len() as u32,
        );
    };
    let yaml = lines[1..close].join("\n");
    let body = lines[close + 1..].join("\n");
    let span = Span::new(0, 0, close as u32, 3);
    let keys = frontmatter_keys(&lines[1..close], 1);

    let mut quoted = Vec::new();
    let parsed = serde_yaml::from_str::<serde_yaml::Value>(&yaml).or_else(|e| {
        // `argument-hint: [env] [region]` is how the agent docs write it, but
        // it isn't YAML. Quote such values and try again.
        let (fixed, keys) = quote_bracket_values(&lines[1..close]);
        if keys.is_empty() {
            return Err(e);
        }
        match serde_yaml::from_str::<serde_yaml::Value>(&fixed) {
            Ok(v) => {
                quoted = keys;
                Ok(v)
            }
            Err(_) => Err(e),
        }
    });
    let (state, values) = match parsed {
        Ok(serde_yaml::Value::Mapping(m)) => (FrontmatterState::Ok, m),
        Ok(serde_yaml::Value::Null) => (FrontmatterState::Ok, serde_yaml::Mapping::new()),
        Ok(_) => (
            FrontmatterState::Invalid {
                message: "frontmatter must be `key: value` pairs".into(),
                line: 1,
            },
            serde_yaml::Mapping::new(),
        ),
        Err(e) => {
            // serde_yaml lines are 1-based within the YAML; the YAML starts on file line 1.
            let line = e.location().map(|l| l.line() as u32).unwrap_or(1);
            (
                FrontmatterState::Invalid {
                    message: e.to_string(),
                    line,
                },
                serde_yaml::Mapping::new(),
            )
        }
    };
    (
        Frontmatter {
            state,
            values,
            keys,
            span,
            quoted,
        },
        body,
        (close + 1) as u32,
    )
}

/// Quote top-level values like `[a] [b]` that aren't valid YAML on their own.
fn quote_bracket_values(lines: &[&str]) -> (String, Vec<String>) {
    let mut keys = Vec::new();
    let fixed: Vec<String> = lines
        .iter()
        .map(|line| {
            let Some((k, v)) = line.split_once(':') else {
                return line.to_string();
            };
            let v = v.trim();
            let top = !line.starts_with([' ', '\t', '-', '#']);
            if top
                && v.starts_with(['[', '{'])
                && serde_yaml::from_str::<serde_yaml::Value>(&format!("x: {v}")).is_err()
            {
                keys.push(k.trim().to_string());
                format!("{k}: '{}'", v.replace('\'', "''"))
            } else {
                line.to_string()
            }
        })
        .collect();
    (fixed.join("\n"), keys)
}

/// Top-level `key:` lines, with the extent of each value (continuation lines
/// are indented or list items).
fn frontmatter_keys(lines: &[&str], first_line: u32) -> Vec<Key> {
    let mut keys: Vec<Key> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let line_no = first_line + i as u32;
        let starts_key = !line.starts_with(' ')
            && !line.starts_with('\t')
            && !line.starts_with('-')
            && !line.starts_with('#');
        let key = starts_key
            .then(|| line.split_once(':'))
            .flatten()
            .map(|(k, _)| k.trim())
            .filter(|k| {
                !k.is_empty()
                    && k.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            });
        match key {
            Some(k) => keys.push(Key {
                name: k.to_string(),
                span: Span::new(line_no, 0, line_no, utf16_len(k)),
                value_span: Span::line(line_no, utf16_len(line.trim_end())),
            }),
            None if !line.trim().is_empty() => {
                if let Some(last) = keys.last_mut() {
                    last.value_span.end_line = line_no;
                    last.value_span.end_col = utf16_len(line.trim_end());
                }
            }
            None => {}
        }
    }
    keys
}

/// A fenced code block in the body.
#[derive(Debug, Clone, Copy)]
struct Fence {
    /// Byte range of the whole block, fences included.
    start: usize,
    end: usize,
    /// Byte range of the content between the fences.
    content_start: usize,
    content_end: usize,
    /// Opened with exactly ```` ```! ````: a command block.
    command: bool,
    /// Has a closing fence.
    closed: bool,
}

/// Fenced code blocks, CommonMark-style: up to three spaces of indent, a run
/// of at least three backticks or tildes, closed by a run of the same
/// character at least as long. A ```` ```! ```` inside a longer fence is part
/// of that block's content, not a command.
fn fences(body: &str) -> Vec<Fence> {
    let mut out = Vec::new();
    // (start, content_start, char, len, command)
    let mut open: Option<(usize, usize, u8, usize, bool)> = None;
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        let text = line.trim_end_matches(['\n', '\r']);
        let indent = text.len() - text.trim_start_matches(' ').len();
        let t = &text[indent..];
        let run = |c: u8| t.bytes().take_while(|&b| b == c).count();
        let (ch, len) = match (run(b'`'), run(b'~')) {
            (n, _) if n >= 3 => (b'`', n),
            (_, n) if n >= 3 => (b'~', n),
            _ => (0, 0),
        };
        match open {
            None if indent <= 3 && len >= 3 => {
                let info = t[len..].trim();
                // A backtick fence's info string can't contain backticks.
                if !(ch == b'`' && info.contains('`')) {
                    let command = ch == b'`' && info == "!";
                    open = Some((offset, offset + line.len(), ch, len, command));
                }
            }
            Some((start, content_start, c, n, command))
                if indent <= 3 && ch == c && len >= n && t[len..].trim().is_empty() =>
            {
                out.push(Fence {
                    start,
                    end: offset + text.len(),
                    content_start,
                    content_end: offset,
                    command,
                    closed: true,
                });
                open = None;
            }
            _ => {}
        }
        offset += line.len();
    }
    if let Some((start, content_start, _, _, command)) = open {
        out.push(Fence {
            start,
            end: body.len(),
            content_start,
            content_end: body.len(),
            command,
            closed: false,
        });
    }
    out
}

/// Byte ranges of ordinary (non-command) fenced blocks.
fn fenced_ranges(body: &str) -> Vec<(usize, usize)> {
    fences(body)
        .into_iter()
        .filter(|f| !f.command)
        .map(|f| (f.start, f.end))
        .collect()
}

/// Byte ranges of the body that are code: every fenced block (command
/// blocks included) and every inline code span on a line outside them
/// (inline commands included).
pub(crate) fn code_ranges(body: &str) -> Vec<(usize, usize)> {
    let blocks: Vec<(usize, usize)> = fences(body).iter().map(|f| (f.start, f.end)).collect();
    let mut out = blocks.clone();
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        if !in_ranges(&blocks, offset) {
            let b = line.as_bytes();
            let mut i = 0;
            while i < b.len() {
                if b[i] != b'`' {
                    i += 1;
                    continue;
                }
                let n = b[i..].iter().take_while(|&&c| c == b'`').count();
                // The span closes at the next run of exactly `n` backticks.
                let mut j = i + n;
                let mut close = None;
                while j < b.len() {
                    if b[j] == b'`' {
                        let m = b[j..].iter().take_while(|&&c| c == b'`').count();
                        if m == n {
                            close = Some(j + m);
                            break;
                        }
                        j += m;
                    } else {
                        j += 1;
                    }
                }
                match close {
                    Some(end) => {
                        out.push((offset + i, offset + end));
                        i = end;
                    }
                    None => i += n,
                }
            }
        }
        offset += line.len();
    }
    out
}

fn in_ranges(ranges: &[(usize, usize)], at: usize) -> bool {
    ranges.iter().any(|&(s, e)| at >= s && at < e)
}

/// Inline !`cmd` and ```! blocks: (form, start, end, cmd_start, cmd_end).
/// Inline commands inside ordinary fenced code blocks are skipped: skills
/// that teach the syntax show it in fences, and those don't run.
fn find_commands(
    body: &str,
    ordinary: &[(usize, usize)],
) -> Vec<(CommandForm, usize, usize, usize, usize)> {
    let mut out: Vec<(CommandForm, usize, usize, usize, usize)> = fences(body)
        .into_iter()
        .filter(|f| f.command && f.closed)
        .map(|f| {
            (
                CommandForm::Block,
                f.start,
                f.end,
                f.content_start,
                f.content_end,
            )
        })
        .collect();
    let blocks: Vec<(usize, usize)> = out.iter().map(|c| (c.1, c.2)).collect();
    let bytes = body.as_bytes();

    // !`inline`
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'!'
            && bytes[i + 1] == b'`'
            && !in_ranges(&blocks, i)
            && !in_ranges(ordinary, i)
        {
            // Only at the start of a line or after whitespace; `(!`x`)` and
            // `KEY=!`x`` stay literal text.
            let prev_ok = i == 0 || bytes[i - 1].is_ascii_whitespace();
            if prev_ok {
                if let Some(close) = body[i + 2..].find(['`', '\n']) {
                    let close = i + 2 + close;
                    if bytes[close] == b'`' && close > i + 2 {
                        out.push((CommandForm::Inline, i, close + 1, i + 2, close));
                        i = close + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out.sort_by_key(|c| c.1);
    out
}

/// All placeholders, in order: (kind, start, end, escaped).
///
/// A single backslash directly before an argument placeholder (`\$1`,
/// `\$ARGUMENTS`, `\$name`) makes it literal text; the range then starts at
/// the backslash, which the agent removes. A doubled backslash doesn't
/// escape, and backslashes never stop a `${CLAUDE_*}` variable.
fn find_substitutions(body: &str, named: &[String]) -> Vec<(SubstKind, usize, usize, bool)> {
    let bytes = body.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'$' {
            i += 1;
            continue;
        }
        let Some((kind, len)) = token_at(&body[i + 1..], named) else {
            i += 1;
            continue;
        };
        let end = i + 1 + len;
        let single_backslash = i > 0 && bytes[i - 1] == b'\\' && !(i > 1 && bytes[i - 2] == b'\\');
        if single_backslash && !matches!(kind, SubstKind::Variable(_)) {
            out.push((kind, i - 1, end, true));
        } else {
            out.push((kind, i, end, false));
        }
        i = end;
    }
    out
}

/// The placeholder at the start of `rest` (the text after a `$`), and its length.
fn token_at(rest: &str, named: &[String]) -> Option<(SubstKind, usize)> {
    // $ARGUMENTS[n] / $ARGUMENTS
    if let Some(after) = rest.strip_prefix("ARGUMENTS") {
        if let Some((n, digits)) = after
            .strip_prefix('[')
            .and_then(|s| s.split_once(']'))
            .and_then(|(n, _)| n.parse::<usize>().ok().map(|v| (v, n.len())))
        {
            return Some((SubstKind::Index(n), "ARGUMENTS".len() + digits + 2));
        }
        if !after.starts_with(is_word_char) {
            return Some((SubstKind::Arguments, "ARGUMENTS".len()));
        }
    }
    // ${NAME}
    if let Some((name, _)) = rest.strip_prefix('{').and_then(|s| s.split_once('}')) {
        let len = name.len() + 2;
        if name.starts_with("CLAUDE_")
            && name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())
        {
            return Some((SubstKind::Variable(name.to_string()), len));
        }
        if named.iter().any(|n| n == name) {
            return Some((SubstKind::Named(name.to_string()), len));
        }
    }
    // $n
    let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && !rest[digits..].starts_with(is_word_char) {
        if let Ok(n) = rest[..digits].parse::<usize>() {
            return Some((SubstKind::Positional(n), digits));
        }
    }
    // $name (longest declared name that matches)
    named
        .iter()
        .filter(|n| rest.starts_with(n.as_str()) && !rest[n.len()..].starts_with(is_name_char))
        .max_by_key(|n| n.len())
        .map(|n| (SubstKind::Named(n.clone()), n.len()))
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

struct RawLink {
    text: String,
    /// The destination as Markdown reads it (escapes and entities resolved).
    decoded: String,
    target: String,
    image: bool,
    start: usize,
    end: usize,
    target_start: usize,
    target_end: usize,
}

/// Links and images to local files, found with a CommonMark parser (so code
/// spans, fences, reference-style links and parentheses in paths all behave
/// as Markdown says). For reference links the target span points at the
/// definition, where the path is written.
fn find_links(body: &str, _fences: &[(usize, usize)]) -> Vec<RawLink> {
    use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};
    let parser = Parser::new_ext(body, Options::empty());
    let defs: Vec<(String, std::ops::Range<usize>)> = parser
        .reference_definitions()
        .iter()
        .map(|(label, def)| (label.to_lowercase(), def.span.clone()))
        .collect();
    let mut out = Vec::new();
    let mut open: Option<(RawLink, LinkType)> = None;
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::Link {
                link_type,
                id,
                dest_url,
                ..
            })
            | Event::Start(Tag::Image {
                link_type,
                id,
                dest_url,
                ..
            }) => {
                let image = body[range.clone()].starts_with('!');
                let (target_start, target_end) = match link_type {
                    LinkType::Inline => inline_dest(body, range.clone()),
                    LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut => defs
                        .iter()
                        .find(|(l, _)| *l == id.to_lowercase())
                        .map(|(_, span)| definition_dest(body, span.clone()))
                        .unwrap_or((range.start, range.start)),
                    _ => (range.start, range.start),
                };
                open = Some((
                    RawLink {
                        text: String::new(),
                        decoded: dest_url.to_string(),
                        target: body[target_start..target_end].to_string(),
                        image,
                        start: range.start,
                        end: range.end,
                        target_start,
                        target_end,
                    },
                    link_type,
                ));
            }
            Event::Text(t) | Event::Code(t) => {
                if let Some((link, _)) = open.as_mut() {
                    link.text.push_str(&t);
                }
            }
            Event::End(TagEnd::Link) | Event::End(TagEnd::Image) => {
                if let Some((link, link_type)) = open.take() {
                    let kept = matches!(
                        link_type,
                        LinkType::Inline
                            | LinkType::Reference
                            | LinkType::Collapsed
                            | LinkType::Shortcut
                    );
                    if kept && !link.target.is_empty() && is_local(&link.target) {
                        out.push(link);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The destination of an inline link `[text](dest "title")` within `range`.
fn inline_dest(body: &str, range: std::ops::Range<usize>) -> (usize, usize) {
    let slice = &body[range.clone()];
    let Some(open) = slice.rfind("](").map(|i| i + 2) else {
        return (range.start, range.start);
    };
    let inner_end = slice.len() - usize::from(slice.ends_with(')'));
    let inner = &slice[open..inner_end];
    let lead = inner.len() - inner.trim_start().len();
    let raw = inner.trim_start();
    let len = if let Some(rest) = raw.strip_prefix('<') {
        rest.find('>').map(|i| i + 2).unwrap_or(raw.len())
    } else {
        // Up to the title, if any: whitespace followed by a quote or paren.
        raw.char_indices()
            .find(|&(i, c)| {
                c.is_whitespace() && raw[i..].trim_start().starts_with(['"', '\'', '('])
            })
            .map(|(i, _)| i)
            .unwrap_or(raw.trim_end().len())
    };
    let start = range.start + open + lead;
    (start, start + len)
}

/// The destination in a reference definition `[label]: dest "title"`.
fn definition_dest(body: &str, span: std::ops::Range<usize>) -> (usize, usize) {
    let slice = &body[span.clone()];
    let Some(colon) = slice.find("]:").map(|i| i + 2) else {
        return (span.start, span.start);
    };
    let rest = &slice[colon..];
    let lead = rest.len() - rest.trim_start().len();
    let raw = rest.trim_start();
    let len = if let Some(r) = raw.strip_prefix('<') {
        r.find('>').map(|i| i + 2).unwrap_or(raw.len())
    } else {
        raw.find(char::is_whitespace).unwrap_or(raw.len())
    };
    let start = span.start + colon + lead;
    (start, start + len)
}

fn is_local(target: &str) -> bool {
    let t = target.trim_start_matches('<');
    !(t.is_empty()
        || t.starts_with('#')
        || t.contains("://")
        || t.starts_with("mailto:")
        || t.starts_with("data:")
        || t.starts_with("tel:"))
}

/// The file part of a link target: no `<>`, title, `#anchor` or `?query`;
/// `%20` decoded; `./` dropped.
pub fn link_path(target: &str) -> String {
    let t = target.trim();
    let t = if let Some(inner) = t.strip_prefix('<') {
        inner.split('>').next().unwrap_or(inner)
    } else {
        t.split_whitespace().next().unwrap_or(t)
    };
    let t = t.split(['#', '?']).next().unwrap_or(t);
    let t = t.replace("%20", " ");
    let t = t.strip_prefix("${CLAUDE_SKILL_DIR}/").unwrap_or(&t);
    t.trim_start_matches("./").to_string()
}

/// Shell-style split of an argument string: whitespace separates words;
/// single quotes keep everything literal; double quotes group words, with
/// `\` escaping `"`, `\`, `$` and `` ` `` inside them; outside quotes, `\`
/// escapes the next character.
pub fn split_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut word = false;
    let mut chars = args.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') => quote = None,
            (Some('"'), '"') => quote = None,
            (Some('"'), '\\') => match chars.peek() {
                Some(&n) if matches!(n, '"' | '\\' | '$' | '`') => {
                    cur.push(n);
                    chars.next();
                }
                _ => cur.push('\\'),
            },
            (Some(_), c) => cur.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                word = true;
            }
            (None, '\\') => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
                word = true;
            }
            (None, c) if c.is_whitespace() => {
                if word {
                    out.push(std::mem::take(&mut cur));
                }
                word = false;
            }
            (None, c) => {
                cur.push(c);
                word = true;
            }
        }
    }
    if word {
        out.push(cur);
    }
    out
}

/// Join words into an argument string that [`split_args`] splits back into
/// the same words.
pub fn join_args(words: &[String]) -> String {
    words
        .iter()
        .map(|w| {
            let plain = !w.is_empty()
                && w.chars()
                    .all(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '\\'));
            if plain {
                w.clone()
            } else {
                format!("'{}'", w.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Converts body byte offsets to (line, UTF-16 column).
struct LineIndex {
    starts: Vec<usize>,
}

impl LineIndex {
    fn new(text: &str) -> Self {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        Self { starts }
    }

    fn pos(&self, text: &str, offset: usize) -> (u32, u32) {
        let line = self.starts.partition_point(|&s| s <= offset) - 1;
        let col = utf16_len(&text[self.starts[line]..offset]);
        (line as u32, col)
    }
}

pub(crate) fn utf16_len(s: &str) -> u32 {
    s.encode_utf16().count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKILL: &str = "---\nname: fix-issue\ndescription: Fix a GitHub issue. Use when asked to fix an issue.\nallowed-tools: Bash(gh issue view *) Read\narguments: [issue, branch]\n---\n# Fix $issue\n\nAll: $ARGUMENTS, first $0, second $ARGUMENTS[1], branch ${branch}.\nDir: ${CLAUDE_SKILL_DIR}/scripts/run.sh\nIssue: !`gh issue view $0`\nSee [guide](references/guide.md#top) and ![img](assets/a.png).\n\n```!\ngit status --short\n```\n\n```md\n[not a link](nope.md) and !`not run either`\n```\n";

    #[test]
    fn frontmatter_fields_and_keys() {
        let s = parse(SKILL);
        assert_eq!(s.frontmatter.state, FrontmatterState::Ok);
        assert_eq!(s.frontmatter.name().as_deref(), Some("fix-issue"));
        assert_eq!(
            s.frontmatter.list("allowed-tools"),
            vec!["Bash(gh issue view *)", "Read"]
        );
        assert_eq!(s.frontmatter.list("arguments"), vec!["issue", "branch"]);
        assert_eq!(s.frontmatter.key("arguments").unwrap().span.line, 4);
        assert_eq!(s.body_line, 6);
    }

    #[test]
    fn substitutions_with_positions() {
        let s = parse(SKILL);
        let kinds: Vec<_> = s.substitutions.iter().map(|x| x.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                SubstKind::Named("issue".into()),
                SubstKind::Arguments,
                SubstKind::Positional(0),
                SubstKind::Index(1),
                SubstKind::Named("branch".into()),
                SubstKind::Variable("CLAUDE_SKILL_DIR".into()),
                SubstKind::Positional(0),
            ]
        );
        let first = &s.substitutions[0];
        assert_eq!(first.span, Span::new(6, 6, 6, 12));
    }

    #[test]
    fn commands_inline_and_block() {
        let s = parse(SKILL);
        let cmds: Vec<_> = s
            .commands
            .iter()
            .map(|c| (c.form, c.command.as_str()))
            .collect();
        assert_eq!(
            cmds,
            vec![
                (CommandForm::Inline, "gh issue view $0"),
                (CommandForm::Block, "git status --short"),
            ]
        );
        assert_eq!(s.commands[0].span.line, 10);
    }

    #[test]
    fn links_skip_code_and_urls() {
        let s = parse(SKILL);
        let paths: Vec<_> = s.links.iter().map(|l| (l.path.as_str(), l.image)).collect();
        assert_eq!(
            paths,
            vec![("references/guide.md", false), ("assets/a.png", true)]
        );
        let l = &s.links[0];
        assert_eq!(l.target_span.line, 11);
        assert_eq!(l.target_span.col, 12);
    }

    #[test]
    fn missing_and_unclosed_frontmatter() {
        assert_eq!(parse("# hi\n").frontmatter.state, FrontmatterState::Missing);
        assert_eq!(
            parse("---\nname: x\n").frontmatter.state,
            FrontmatterState::Unclosed
        );
        assert!(matches!(
            parse("---\ndescription: a: b\n---\n").frontmatter.state,
            FrontmatterState::Invalid { .. }
        ));
    }

    #[test]
    fn prose_is_not_a_command_or_substitution() {
        let s = parse("---\nname: a\ndescription: b\n---\nWow!`x` (!`y`) costs $5.00 and $PATH and $ARGUMENTSX\n");
        assert!(s.commands.is_empty());
        // `$5.00` is still `$5` to the agent: report it so the author sees it.
        assert_eq!(s.substitutions.len(), 1);
        assert_eq!(s.substitutions[0].kind, SubstKind::Positional(5));
    }

    #[test]
    fn args_round_trip() {
        let cases: Vec<Vec<&str>> = vec![
            vec!["O'Reilly", "tail"],
            vec!["a\"b c", "tail"],
            vec!["", "x"],
            vec!["back\\slash", "$HOME", "`x`"],
            vec!["two words", "it's"],
        ];
        for words in cases {
            let words: Vec<String> = words.into_iter().map(String::from).collect();
            assert_eq!(
                split_args(&join_args(&words)),
                words,
                "{}",
                join_args(&words)
            );
        }
        assert_eq!(split_args(r"a\ b c"), vec!["a b", "c"]);
        assert_eq!(split_args(r#""say \"hi\"" x"#), vec!["say \"hi\"", "x"]);
    }

    #[test]
    fn args_split_like_a_shell() {
        assert_eq!(
            split_args(r#"123 "two words" 'x y' z"#),
            vec!["123", "two words", "x y", "z"]
        );
        assert_eq!(split_args(r#"a "" b"#), vec!["a", "", "b"]);
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn items_keep_parentheses() {
        assert_eq!(
            split_items("Bash(git add *), Read  Grep"),
            vec!["Bash(git add *)", "Read", "Grep"]
        );
    }

    #[test]
    fn link_paths() {
        assert_eq!(link_path("./a/b.md#x"), "a/b.md");
        assert_eq!(link_path("<a b.md>"), "a b.md");
        assert_eq!(link_path("a%20b.md \"title\""), "a b.md");
        assert_eq!(link_path("${CLAUDE_SKILL_DIR}/jobs/x.md"), "jobs/x.md");
    }

    #[test]
    fn bracket_hints_parse_leniently() {
        let s = parse("---\nname: a\ndescription: d\nargument-hint: [env] [region]\n---\nb\n");
        assert_eq!(s.frontmatter.state, FrontmatterState::Ok);
        assert_eq!(
            s.frontmatter.argument_hint().as_deref(),
            Some("[env] [region]")
        );
        assert_eq!(s.frontmatter.quoted, vec!["argument-hint"]);
    }

    #[test]
    fn nested_fences_hide_command_examples() {
        let s = parse("---\nname: a\ndescription: d\n---\n````markdown\n```!\ngit status\n```\n````\n\n```!\nreal\n```\n");
        let cmds: Vec<_> = s.commands.iter().map(|c| c.command.as_str()).collect();
        assert_eq!(cmds, vec!["real"]);
    }

    #[test]
    fn reference_links_and_parentheses() {
        let s = parse("---\nname: a\ndescription: d\n---\nSee [guide][g], [v2](docs/guide(v2).md) and `[not](a.md)`.\n\n[g]: refs/missing.md \"Title\"\n");
        let paths: Vec<_> = s.links.iter().map(|l| l.path.as_str()).collect();
        assert_eq!(paths, vec!["refs/missing.md", "docs/guide(v2).md"]);
        // A reference link's target span points at the definition.
        assert_eq!(s.links[0].target_span.line, 6);
        assert_eq!(
            s.line_text(6)
                [s.links[0].target_span.col as usize..s.links[0].target_span.end_col as usize]
                .to_string(),
            "refs/missing.md"
        );
    }

    #[test]
    fn link_escapes_are_decoded() {
        let s = parse("---\nname: a\ndescription: d\n---\n[s](references/style\\.md)\n");
        assert_eq!(s.links[0].path, "references/style.md");
    }

    #[test]
    fn escapes_are_recorded() {
        let s = parse(
            "---\nname: a\ndescription: d\n---\n\\$1 and \\\\$2 and \\${CLAUDE_SESSION_ID}\n",
        );
        let e: Vec<_> = s
            .substitutions
            .iter()
            .map(|x| (x.text.as_str(), x.escaped))
            .collect();
        assert_eq!(
            e,
            vec![("$1", true), ("$2", false), ("${CLAUDE_SESSION_ID}", false)]
        );
    }

    #[test]
    fn crlf_files() {
        let s = parse("---\r\nname: a\r\ndescription: b\r\n---\r\nRun !`echo hi`\r\n");
        assert_eq!(s.frontmatter.state, FrontmatterState::Ok);
        assert_eq!(s.commands.len(), 1);
        assert_eq!(s.commands[0].command, "echo hi");
    }
}
