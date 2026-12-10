//! Semantic tokens for syntax highlighting.

use once_cell::sync::Lazy;
use skillsdbg_core::parse::{FrontmatterState, Skill, Span};
use tower_lsp::lsp_types::{SemanticToken, SemanticTokenType, SemanticTokensLegend};

use crate::text::{utf16_len, Lines};

/// Token types for prompt files.
pub const TOKEN_TYPES: &[SemanticTokenType] = &[
    SemanticTokenType::COMMENT,   // 0: // @rule, // @condition
    SemanticTokenType::KEYWORD,   // 1: {% if %}, {% for %}, YAML keywords
    SemanticTokenType::VARIABLE,  // 2: {{ variable }}, $ARGUMENTS, ${CLAUDE_SESSION_ID}
    SemanticTokenType::STRING,    // 3: plain text, YAML values
    SemanticTokenType::MACRO,     // 4: annotation names, `!command`
    SemanticTokenType::OPERATOR,  // 5: {{ }}, {% %}, ---, :
    SemanticTokenType::PROPERTY,  // 6: YAML keys (name, description, etc.)
    SemanticTokenType::NAMESPACE, // 7: file references (references/, scripts/)
];

/// Semantic tokens legend.
pub static LEGEND: Lazy<SemanticTokensLegend> = Lazy::new(|| SemanticTokensLegend {
    token_types: TOKEN_TYPES.to_vec(),
    token_modifiers: vec![],
});

/// Token type indices.
const TOKEN_COMMENT: u32 = 0;
const TOKEN_KEYWORD: u32 = 1;
const TOKEN_VARIABLE: u32 = 2;
const TOKEN_MACRO: u32 = 4;
const TOKEN_OPERATOR: u32 = 5;
const TOKEN_PROPERTY: u32 = 6;
const TOKEN_NAMESPACE: u32 = 7;

/// Tokenize document content into semantic tokens.
pub fn tokenize(content: &str) -> Vec<SemanticToken> {
    let mut tokens = Vec::new();
    let mut prev_line = 0u32;
    let mut prev_char = 0u32;

    for (line_num, line) in content.lines().enumerate() {
        let line_num = line_num as u32;
        let trimmed = line.trim();

        // Handle annotation comments
        if trimmed.starts_with("// @") {
            // The entire comment
            let start_col = line.find("//").unwrap_or(0) as u32;

            // Comment prefix
            tokens.push(make_token(
                line_num,
                start_col,
                &mut prev_line,
                &mut prev_char,
                5, // "// @" length
                TOKEN_COMMENT,
            ));

            // Annotation type (rule, condition, breakpoint)
            if let Some(rest) = trimmed.strip_prefix("// @") {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if !parts.is_empty() {
                    let annotation_type = parts[0];
                    let type_start = start_col + 4; // after "// @"

                    tokens.push(make_token(
                        line_num,
                        type_start,
                        &mut prev_line,
                        &mut prev_char,
                        annotation_type.len() as u32,
                        TOKEN_KEYWORD,
                    ));

                    // Annotation ID (e.g., RULE:NAME)
                    if parts.len() > 1 {
                        let id = parts[1];
                        let id_start = type_start + annotation_type.len() as u32 + 1;

                        tokens.push(make_token(
                            line_num,
                            id_start,
                            &mut prev_line,
                            &mut prev_char,
                            id.len() as u32,
                            TOKEN_MACRO,
                        ));
                    }
                }
            }
            continue;
        }

        // Handle control blocks {% ... %}
        if trimmed.starts_with("{%") {
            let start_col = line.find("{%").unwrap_or(0) as u32;

            // Opening {%
            tokens.push(make_token(
                line_num,
                start_col,
                &mut prev_line,
                &mut prev_char,
                2,
                TOKEN_OPERATOR,
            ));

            // Keyword (if, for, else, endif, endfor)
            if let Some(rest) = trimmed.strip_prefix("{%") {
                if let Some(inner) = rest.strip_suffix("%}") {
                    let inner = inner.trim();
                    let keyword = inner.split_whitespace().next().unwrap_or("");

                    if !keyword.is_empty() {
                        // Find keyword position
                        if let Some(kw_offset) = line.find(keyword) {
                            tokens.push(make_token(
                                line_num,
                                kw_offset as u32,
                                &mut prev_line,
                                &mut prev_char,
                                keyword.len() as u32,
                                TOKEN_KEYWORD,
                            ));
                        }
                    }
                }
            }

            // Closing %}
            if let Some(end_pos) = line.find("%}") {
                tokens.push(make_token(
                    line_num,
                    end_pos as u32,
                    &mut prev_line,
                    &mut prev_char,
                    2,
                    TOKEN_OPERATOR,
                ));
            }
            continue;
        }

        // Handle variable interpolations {{ ... }}
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            if i + 1 < chars.len() && chars[i] == '{' && chars[i + 1] == '{' {
                // Opening {{
                tokens.push(make_token(
                    line_num,
                    i as u32,
                    &mut prev_line,
                    &mut prev_char,
                    2,
                    TOKEN_OPERATOR,
                ));

                // Find variable name
                let mut var_start = i + 2;
                while var_start < chars.len() && chars[var_start].is_whitespace() {
                    var_start += 1;
                }

                let mut var_end = var_start;
                while var_end < chars.len()
                    && chars[var_end] != '}'
                    && !chars[var_end].is_whitespace()
                {
                    var_end += 1;
                }

                if var_end > var_start {
                    tokens.push(make_token(
                        line_num,
                        var_start as u32,
                        &mut prev_line,
                        &mut prev_char,
                        (var_end - var_start) as u32,
                        TOKEN_VARIABLE,
                    ));
                }

                // Find closing }}
                let mut close_pos = var_end;
                while close_pos + 1 < chars.len() {
                    if chars[close_pos] == '}' && chars[close_pos + 1] == '}' {
                        tokens.push(make_token(
                            line_num,
                            close_pos as u32,
                            &mut prev_line,
                            &mut prev_char,
                            2,
                            TOKEN_OPERATOR,
                        ));
                        i = close_pos + 2;
                        break;
                    }
                    close_pos += 1;
                }

                if close_pos + 1 >= chars.len() {
                    i = chars.len();
                }
                continue;
            }

            i += 1;
        }
    }

    tokens
}

/// Tokenize a SKILL.md from its parsed spans: the frontmatter delimiters
/// and keys, `$…` placeholders, !`commands` and link targets.
pub fn tokenize_skill(skill: &Skill) -> Vec<SemanticToken> {
    let lines = Lines::new(&skill.source);
    // (line, start, end, type), single-line, UTF-16 columns.
    let mut raw: Vec<(u32, u32, u32, u32)> = Vec::new();
    // Split a possibly multi-line span into one piece per line.
    let push = |span: Span, kind: u32, raw: &mut Vec<(u32, u32, u32, u32)>| {
        for line in span.line..=span.end_line {
            let start = if line == span.line { span.col } else { 0 };
            let end = if line == span.end_line {
                span.end_col
            } else {
                utf16_len(lines.line(line))
            };
            if end > start {
                raw.push((line, start, end, kind));
            }
        }
    };

    let fm = &skill.frontmatter;
    if !matches!(fm.state, FrontmatterState::Missing) {
        push(Span::line(0, 3), TOKEN_OPERATOR, &mut raw);
    }
    if !matches!(
        fm.state,
        FrontmatterState::Missing | FrontmatterState::Unclosed
    ) {
        push(Span::line(fm.span.end_line, 3), TOKEN_OPERATOR, &mut raw);
    }
    for key in &fm.keys {
        push(key.span, TOKEN_PROPERTY, &mut raw);
    }
    for c in &skill.commands {
        push(c.span, TOKEN_MACRO, &mut raw);
    }
    for l in &skill.links {
        push(l.target_span, TOKEN_NAMESPACE, &mut raw);
    }
    // Placeholders win over the command or link they sit in. An escaped
    // one (`\$1`) is plain text to the agent, so it isn't highlighted.
    let mut subs = Vec::new();
    for s in skill.substitutions.iter().filter(|s| !s.escaped) {
        push(s.span, TOKEN_VARIABLE, &mut subs);
    }
    let mut pieces = Vec::new();
    for (line, start, end, kind) in raw {
        let mut cursor = start;
        let mut holes: Vec<&(u32, u32, u32, u32)> = subs
            .iter()
            .filter(|s| s.0 == line && s.1 < end && s.2 > start)
            .collect();
        holes.sort();
        for h in holes {
            if h.1 > cursor {
                pieces.push((line, cursor, h.1, kind));
            }
            cursor = cursor.max(h.2);
        }
        if end > cursor {
            pieces.push((line, cursor, end, kind));
        }
    }
    pieces.extend(subs);
    pieces.sort();

    let mut tokens = Vec::new();
    let (mut prev_line, mut prev_char) = (0u32, 0u32);
    let mut last_end = (0u32, 0u32);
    for (line, start, end, kind) in pieces {
        // Never overlap (the protocol requires it).
        if (line, start) < last_end {
            continue;
        }
        tokens.push(make_token(
            line,
            start,
            &mut prev_line,
            &mut prev_char,
            end - start,
            kind,
        ));
        last_end = (line, end);
    }
    tokens
}

/// Create a semantic token with delta encoding.
fn make_token(
    line: u32,
    char: u32,
    prev_line: &mut u32,
    prev_char: &mut u32,
    length: u32,
    token_type: u32,
) -> SemanticToken {
    let delta_line = line - *prev_line;
    let delta_start = if delta_line == 0 {
        char - *prev_char
    } else {
        char
    };

    *prev_line = line;
    *prev_char = char;

    SemanticToken {
        delta_line,
        delta_start,
        length,
        token_type,
        token_modifiers_bitset: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_annotation() {
        let content = "// @rule RULE:GREETING";
        let tokens = tokenize(content);
        assert!(!tokens.is_empty());
    }

    #[test]
    fn test_tokenize_variable() {
        let content = "Hello {{ name }}!";
        let tokens = tokenize(content);
        // Should have tokens for {{ and name and }}
        assert!(tokens.len() >= 2);
    }

    #[test]
    fn test_tokenize_control_block() {
        let content = "{% if condition %}";
        let tokens = tokenize(content);
        assert!(!tokens.is_empty());
    }

    #[test]
    fn test_tokenize_skill_frontmatter() {
        let content = r#"---
name: test-skill
description: A test skill
allowed-tools:
  - Read
  - Grep
---
Search for $ARGUMENTS"#;
        let tokens = tokenize_skill(&skillsdbg_core::parse(content));
        // Should have tokens for ---, name:, description:, etc.
        assert!(!tokens.is_empty());
    }

    #[test]
    fn test_tokenize_skill_substitutions() {
        let content = r#"---
name: test
description: test
---
Search for $ARGUMENTS
Session: ${CLAUDE_SESSION_ID}"#;
        let tokens = tokenize_skill(&skillsdbg_core::parse(content));
        // Should have tokens for $ARGUMENTS and ${CLAUDE_SESSION_ID}
        assert!(!tokens.is_empty());
    }

    #[test]
    fn escaped_placeholders_are_plain_text() {
        let content = "---\nname: test\ndescription: test\n---\nCosts \\$5, for $0\n";
        let tokens = tokenize_skill(&skillsdbg_core::parse(content));
        let body: Vec<_> = tokens[4..]
            .iter()
            .map(|t| (t.delta_line, t.delta_start, t.length, t.token_type))
            .collect();
        // Only `$0` (column 15), not `\$5`.
        assert_eq!(body, vec![(1, 15, 2, TOKEN_VARIABLE)]);
    }

    #[test]
    fn test_tokenize_skill_command() {
        let content = r#"---
name: test
description: test
---
Current status: !`git status $0`"#;
        let tokens = tokenize_skill(&skillsdbg_core::parse(content));
        // ---, name, description, ---, then the command split around `$0`.
        let body: Vec<_> = tokens[4..]
            .iter()
            .map(|t| (t.delta_line, t.delta_start, t.length, t.token_type))
            .collect();
        assert_eq!(
            body,
            vec![
                (1, 16, 13, TOKEN_MACRO),
                (0, 13, 2, TOKEN_VARIABLE),
                (0, 2, 1, TOKEN_MACRO),
            ]
        );
    }
}
