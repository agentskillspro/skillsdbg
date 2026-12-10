//! `.prompt.rtpl` templates and plain prompts: annotation IR, outline,
//! syntax checks and code lenses.

use skillsdbg_ir::{IRKind, IRNode, PromptDiagnostic, PromptIR, TextRange};
use skillsdbg_template::{parse_annotations, AnnotationKind};
use tower_lsp::lsp_types::{
    CodeLens, Command, Diagnostic, DiagnosticSeverity, DocumentSymbol, NumberOrString, Position,
    Range, SymbolKind, Url,
};

/// IR from a template's `// @rule`, `// @condition`, … annotations.
pub fn generate_ir(uri: &Url, content: &str, version: i32) -> PromptIR {
    let nodes = parse_annotations(content)
        .into_iter()
        .map(|ann| IRNode {
            id: ann.id,
            kind: match ann.kind {
                AnnotationKind::Rule => IRKind::Rule,
                AnnotationKind::Condition => IRKind::Condition,
                AnnotationKind::Breakpoint => IRKind::Breakpoint,
                AnnotationKind::Provider => IRKind::Directive,
            },
            label: None,
            range: ann.range,
            meta: Default::default(),
        })
        .collect();
    PromptIR {
        uri: uri.to_string(),
        version,
        nodes,
        meta: None,
    }
}

fn to_range(range: &TextRange) -> Range {
    Range::new(
        Position::new(range.start_line, range.start_col),
        Position::new(range.end_line, range.end_col),
    )
}

/// IR nodes as outline symbols.
pub fn symbols(ir: &PromptIR) -> Vec<DocumentSymbol> {
    ir.nodes
        .iter()
        .map(|node| {
            let kind = match node.kind {
                IRKind::Rule => SymbolKind::METHOD,
                IRKind::Condition => SymbolKind::EVENT,
                IRKind::Breakpoint => SymbolKind::BOOLEAN,
                IRKind::Section => SymbolKind::NAMESPACE,
                IRKind::Directive => SymbolKind::PROPERTY,
                IRKind::SkillInstruction => SymbolKind::FUNCTION,
                IRKind::SkillConstraint => SymbolKind::CONSTANT,
            };
            let range = to_range(&node.range);
            #[allow(deprecated)]
            DocumentSymbol {
                name: node.id.clone(),
                detail: node.label.clone(),
                kind,
                tags: None,
                deprecated: None,
                range,
                selection_range: range,
                children: None,
            }
        })
        .collect()
}

pub fn to_lsp(diag: &PromptDiagnostic) -> Diagnostic {
    Diagnostic {
        range: to_range(&diag.range),
        severity: Some(match diag.severity {
            skillsdbg_ir::DiagnosticSeverity::Error => DiagnosticSeverity::ERROR,
            skillsdbg_ir::DiagnosticSeverity::Warning => DiagnosticSeverity::WARNING,
            skillsdbg_ir::DiagnosticSeverity::Info => DiagnosticSeverity::INFORMATION,
        }),
        code: diag.code.clone().map(NumberOrString::String),
        source: Some("skillsdbg".to_string()),
        message: diag.message.clone(),
        ..Default::default()
    }
}

/// "Debug Prompt" at the top and "Run Tests" on each rule.
pub fn code_lenses(uri: &Url, ir: &PromptIR) -> Vec<CodeLens> {
    let mut lenses = vec![CodeLens {
        range: Range::default(),
        command: Some(Command {
            title: "▶ Debug Prompt".to_string(),
            command: "skillsdbg.debug".to_string(),
            arguments: Some(vec![serde_json::json!(uri.to_string())]),
        }),
        data: None,
    }];
    for node in ir.rules() {
        lenses.push(CodeLens {
            range: to_range(&node.range),
            command: Some(Command {
                title: "Run Tests".to_string(),
                command: "skillsdbg.runTests".to_string(),
                arguments: Some(vec![
                    serde_json::json!(uri.to_string()),
                    serde_json::json!(node.id),
                ]),
            }),
            data: None,
        });
    }
    lenses
}

/// Template syntax problems: unmatched `{{ }}` and `{% %}` blocks.
pub fn validate(content: &str) -> Vec<PromptDiagnostic> {
    let mut diagnostics = Vec::new();

    // Check for unmatched {{ }}
    let mut in_var = false;
    let mut var_start_line = 0;
    let mut var_start_col = 0;

    for (line_num, line) in content.lines().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            if i + 1 < chars.len() && chars[i] == '{' && chars[i + 1] == '{' {
                if in_var {
                    diagnostics.push(PromptDiagnostic::error(
                        "Nested {{ not allowed",
                        TextRange::new(line_num as u32, i as u32, line_num as u32, i as u32 + 2),
                    ));
                }
                in_var = true;
                var_start_line = line_num as u32;
                var_start_col = i as u32;
                i += 2;
                continue;
            }

            if i + 1 < chars.len() && chars[i] == '}' && chars[i + 1] == '}' {
                if !in_var {
                    diagnostics.push(PromptDiagnostic::error(
                        "Unexpected }}",
                        TextRange::new(line_num as u32, i as u32, line_num as u32, i as u32 + 2),
                    ));
                }
                in_var = false;
                i += 2;
                continue;
            }

            i += 1;
        }
    }

    if in_var {
        diagnostics.push(PromptDiagnostic::error(
            "Unclosed {{",
            TextRange::new(
                var_start_line,
                var_start_col,
                var_start_line,
                var_start_col + 2,
            ),
        ));
    }

    // Check for unmatched {% %}
    let mut block_stack: Vec<(u32, u32, &str)> = Vec::new();

    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("{%") {
            if let Some(inner) = rest.strip_suffix("%}") {
                let inner = inner.trim();

                if inner.starts_with("if ") {
                    block_stack.push((line_num as u32, 0, "if"));
                } else if inner.starts_with("for ") {
                    block_stack.push((line_num as u32, 0, "for"));
                } else if inner == "else" {
                    if block_stack.is_empty() || block_stack.last().map(|b| b.2) != Some("if") {
                        diagnostics.push(PromptDiagnostic::error(
                            "Unexpected {% else %}",
                            TextRange::new(line_num as u32, 0, line_num as u32, line.len() as u32),
                        ));
                    }
                } else if inner == "endif" {
                    if block_stack.is_empty() || block_stack.last().map(|b| b.2) != Some("if") {
                        diagnostics.push(PromptDiagnostic::error(
                            "Unexpected {% endif %}",
                            TextRange::new(line_num as u32, 0, line_num as u32, line.len() as u32),
                        ));
                    } else {
                        block_stack.pop();
                    }
                } else if inner == "endfor" {
                    if block_stack.is_empty() || block_stack.last().map(|b| b.2) != Some("for") {
                        diagnostics.push(PromptDiagnostic::error(
                            "Unexpected {% endfor %}",
                            TextRange::new(line_num as u32, 0, line_num as u32, line.len() as u32),
                        ));
                    } else {
                        block_stack.pop();
                    }
                }
            }
        }
    }

    for (line, col, block_type) in block_stack {
        diagnostics.push(PromptDiagnostic::error(
            format!("Unclosed {{% {} %}}", block_type),
            TextRange::new(line, col, line, col + 10),
        ));
    }

    diagnostics
}
