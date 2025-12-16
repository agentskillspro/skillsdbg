//! Template parser and evaluator for PromptDbg.
//!
//! Supports:
//! - Variable interpolation: `{{ variable }}`
//! - Conditionals: `{% if condition %} ... {% endif %}`
//! - Loops: `{% for item in items %} ... {% endfor %}`
//! - Annotations: `// @rule RULE:NAME`

use std::collections::HashMap;

use prompt_ir::{PromptDiagnostic, TextRange};
use serde_json::Value;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TemplateError {
    #[error("Parse error at line {line}: {message}")]
    ParseError { line: u32, message: String },

    #[error("Missing variable: {0}")]
    MissingVariable(String),

    #[error("Invalid expression: {0}")]
    InvalidExpression(String),

    #[error("Unclosed block: {0}")]
    UnclosedBlock(String),
}

impl TemplateError {
    pub fn to_diagnostic(&self, range: TextRange) -> PromptDiagnostic {
        PromptDiagnostic::error(self.to_string(), range)
    }
}

/// Result of template rendering.
#[derive(Debug)]
pub struct RenderResult {
    /// The rendered output
    pub output: String,
    /// Variables that were used
    pub variables_used: Vec<String>,
    /// Branches that were taken (for debugging)
    pub branches_taken: Vec<BranchInfo>,
    /// Any warnings during rendering
    pub warnings: Vec<String>,
}

/// Information about a branch taken during rendering.
#[derive(Debug, Clone)]
pub struct BranchInfo {
    pub condition: String,
    pub taken: bool,
    pub range: TextRange,
}

/// Parsed annotation from a prompt file.
#[derive(Debug, Clone)]
pub struct Annotation {
    pub kind: AnnotationKind,
    pub id: String,
    pub attributes: HashMap<String, String>,
    pub range: TextRange,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationKind {
    Rule,
    Condition,
    Breakpoint,
    Provider,
}

/// Render a template with the given context.
pub fn render(template: &str, context: &Value) -> Result<RenderResult, TemplateError> {
    let mut output = String::new();
    let mut variables_used = Vec::new();
    let mut branches_taken = Vec::new();
    let warnings: Vec<String> = Vec::new();

    let lines: Vec<&str> = template.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();

        // Skip annotation comments
        if trimmed.starts_with("// @") {
            output.push_str(line);
            output.push('\n');
            i += 1;
            continue;
        }

        // Handle control flow
        if trimmed.starts_with("{%") {
            let (new_i, block_output, block_vars, block_branches) =
                process_control_block(&lines, i, context)?;
            output.push_str(&block_output);
            variables_used.extend(block_vars);
            branches_taken.extend(block_branches);
            i = new_i;
            continue;
        }

        // Process variable interpolations
        let (processed_line, line_vars) = interpolate_variables(line, context)?;
        output.push_str(&processed_line);
        output.push('\n');
        variables_used.extend(line_vars);

        i += 1;
    }

    // Remove trailing newline if present
    if output.ends_with('\n') {
        output.pop();
    }

    Ok(RenderResult {
        output,
        variables_used,
        branches_taken,
        warnings,
    })
}

/// Parse annotations from template content.
pub fn parse_annotations(template: &str) -> Vec<Annotation> {
    let mut annotations = Vec::new();

    for (line_num, line) in template.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("// @") {
            if let Some(annotation) = parse_annotation_line(rest, line_num as u32) {
                annotations.push(annotation);
            }
        }
    }

    annotations
}

fn parse_annotation_line(content: &str, line: u32) -> Option<Annotation> {
    let parts: Vec<&str> = content.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }

    let (kind, id) = if parts[0].starts_with("rule") || parts[0].starts_with("RULE") {
        (AnnotationKind::Rule, parts.get(1).map(|s| s.to_string()))
    } else if parts[0].starts_with("condition") || parts[0].starts_with("CONDITION") {
        (AnnotationKind::Condition, parts.get(1).map(|s| s.to_string()))
    } else if parts[0].starts_with("breakpoint") || parts[0].starts_with("BREAKPOINT") {
        (AnnotationKind::Breakpoint, parts.get(1).map(|s| s.to_string()))
    } else if parts[0].starts_with("provider") {
        (AnnotationKind::Provider, parts.get(1).map(|s| s.to_string()))
    } else {
        return None;
    };

    let id = id.unwrap_or_else(|| format!("{}:{}", parts[0].to_uppercase(), line));

    // Parse key=value attributes
    let mut attributes = HashMap::new();
    for part in parts.iter().skip(2) {
        if let Some((key, value)) = part.split_once('=') {
            attributes.insert(key.to_string(), value.to_string());
        }
    }

    Some(Annotation {
        kind,
        id,
        attributes,
        range: TextRange::new(line, 0, line, content.len() as u32),
    })
}

fn interpolate_variables(line: &str, context: &Value) -> Result<(String, Vec<String>), TemplateError> {
    let mut result = String::new();
    let mut variables = Vec::new();
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '{' && chars.peek() == Some(&'{') {
            chars.next(); // consume second {

            // Find closing }}
            let mut var_name = String::new();
            let mut found_close = false;

            while let Some(c) = chars.next() {
                if c == '}' && chars.peek() == Some(&'}') {
                    chars.next(); // consume second }
                    found_close = true;
                    break;
                }
                var_name.push(c);
            }

            if !found_close {
                return Err(TemplateError::UnclosedBlock("{{".to_string()));
            }

            let var_name = var_name.trim();
            variables.push(var_name.to_string());

            // Look up variable in context
            let value = get_value_by_path(context, var_name)
                .ok_or_else(|| TemplateError::MissingVariable(var_name.to_string()))?;

            match value {
                Value::String(s) => result.push_str(s),
                Value::Number(n) => result.push_str(&n.to_string()),
                Value::Bool(b) => result.push_str(&b.to_string()),
                Value::Null => result.push_str("null"),
                _ => result.push_str(&value.to_string()),
            }
        } else {
            result.push(c);
        }
    }

    Ok((result, variables))
}

fn get_value_by_path<'a>(context: &'a Value, path: &str) -> Option<&'a Value> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = context;

    for part in parts {
        match current {
            Value::Object(map) => {
                current = map.get(part)?;
            }
            _ => return None,
        }
    }

    Some(current)
}

fn process_control_block(
    lines: &[&str],
    start: usize,
    context: &Value,
) -> Result<(usize, String, Vec<String>, Vec<BranchInfo>), TemplateError> {
    let line = lines[start].trim();

    // Parse {% if condition %}
    if let Some(condition) = line
        .strip_prefix("{%")
        .and_then(|s| s.strip_suffix("%}"))
        .map(|s| s.trim())
        .and_then(|s| s.strip_prefix("if "))
    {
        return process_if_block(lines, start, condition.trim(), context);
    }

    // Unknown control block - skip line
    Ok((start + 1, String::new(), Vec::new(), Vec::new()))
}

fn process_if_block(
    lines: &[&str],
    start: usize,
    condition: &str,
    context: &Value,
) -> Result<(usize, String, Vec<String>, Vec<BranchInfo>), TemplateError> {
    let mut output = String::new();
    let mut variables = Vec::new();
    let mut branches = Vec::new();
    let mut i = start + 1;
    let mut depth = 1;
    let mut in_else = false;
    let mut if_content = String::new();
    let mut else_content = String::new();

    while i < lines.len() && depth > 0 {
        let line = lines[i].trim();

        if line.contains("{% endif %}") {
            depth -= 1;
            if depth == 0 {
                break;
            }
        } else if line.contains("{% if ") {
            depth += 1;
        } else if line.contains("{% else %}") && depth == 1 {
            in_else = true;
            i += 1;
            continue;
        }

        if depth > 0 {
            if in_else {
                else_content.push_str(lines[i]);
                else_content.push('\n');
            } else {
                if_content.push_str(lines[i]);
                if_content.push('\n');
            }
        }

        i += 1;
    }

    // Evaluate condition
    let condition_result = evaluate_condition(condition, context);

    branches.push(BranchInfo {
        condition: condition.to_string(),
        taken: condition_result,
        range: TextRange::new(start as u32, 0, i as u32, 0),
    });

    let content = if condition_result {
        &if_content
    } else {
        &else_content
    };

    // Recursively render the chosen branch
    if !content.is_empty() {
        let result = render(content, context)?;
        output.push_str(&result.output);
        output.push('\n');
        variables.extend(result.variables_used);
        branches.extend(result.branches_taken);
    }

    Ok((i + 1, output, variables, branches))
}

fn evaluate_condition(condition: &str, context: &Value) -> bool {
    // Simple condition evaluation - just check if the path exists and is truthy
    if let Some(value) = get_value_by_path(context, condition) {
        match value {
            Value::Bool(b) => *b,
            Value::Null => false,
            Value::String(s) => !s.is_empty(),
            Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(false),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
        }
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_simple_interpolation() {
        let template = "Hello {{ name }}!";
        let context = json!({ "name": "World" });
        let result = render(template, &context).unwrap();
        assert_eq!(result.output, "Hello World!");
        assert_eq!(result.variables_used, vec!["name"]);
    }

    #[test]
    fn test_nested_variable() {
        let template = "User: {{ user.name }}";
        let context = json!({ "user": { "name": "Alice" } });
        let result = render(template, &context).unwrap();
        assert_eq!(result.output, "User: Alice");
    }

    #[test]
    fn test_if_block() {
        let template = "{% if show_greeting %}\nHello!\n{% endif %}";
        let context = json!({ "show_greeting": true });
        let result = render(template, &context).unwrap();
        assert!(result.output.contains("Hello!"));

        let context_false = json!({ "show_greeting": false });
        let result_false = render(template, &context_false).unwrap();
        assert!(!result_false.output.contains("Hello!"));
    }

    #[test]
    fn test_if_else_block() {
        let template = "{% if formal %}\nDear Sir,\n{% else %}\nHey!\n{% endif %}";

        let formal = json!({ "formal": true });
        let result = render(template, &formal).unwrap();
        assert!(result.output.contains("Dear Sir"));

        let casual = json!({ "formal": false });
        let result = render(template, &casual).unwrap();
        assert!(result.output.contains("Hey!"));
    }

    #[test]
    fn test_parse_annotations() {
        let template = r#"// @rule RULE:GREETING category=style
You are friendly.
// @condition CONDITION:FORMAL
// @breakpoint BREAKPOINT:START"#;

        let annotations = parse_annotations(template);
        assert_eq!(annotations.len(), 3);
        assert_eq!(annotations[0].kind, AnnotationKind::Rule);
        assert_eq!(annotations[0].id, "RULE:GREETING");
        assert_eq!(
            annotations[0].attributes.get("category"),
            Some(&"style".to_string())
        );
    }

    #[test]
    fn test_missing_variable() {
        let template = "Hello {{ name }}!";
        let context = json!({});
        let result = render(template, &context);
        assert!(matches!(result, Err(TemplateError::MissingVariable(_))));
    }
}
