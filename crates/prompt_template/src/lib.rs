//! Template parser and evaluator for PromptDbg.
//!
//! Supports:
//! - Variable interpolation: `{{ variable }}`
//! - Conditionals: `{% if condition %} ... {% endif %}`
//! - Loops: `{% for item in items %} ... {% endfor %}`
//! - Annotations: `// @rule RULE:NAME`
//! - Claude Code skill files (SKILL.md with YAML frontmatter)

pub mod skill;
pub mod skill_directory;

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
#[derive(Debug, Clone)]
pub struct RenderResult {
    /// The rendered output
    pub output: String,
    /// Variables that were used
    pub variables_used: Vec<String>,
    /// Branches that were taken (for debugging)
    pub branches_taken: Vec<BranchInfo>,
    /// Any warnings during rendering
    pub warnings: Vec<String>,
    /// Detailed variable access log
    pub variable_accesses: Vec<VariableAccess>,
    /// Loop iterations performed
    pub loop_iterations: Vec<LoopInfo>,
}

/// Information about a branch taken during rendering.
#[derive(Debug, Clone)]
pub struct BranchInfo {
    /// The condition expression
    pub condition: String,
    /// Whether this branch was taken
    pub taken: bool,
    /// Source range of the entire if/else block
    pub range: TextRange,
    /// Line number where the condition is defined
    pub condition_line: u32,
    /// The evaluated value of the condition
    pub evaluated_value: Option<String>,
    /// Which branch was executed: "if", "else", or "none"
    pub branch_executed: String,
}

/// Information about a variable access.
#[derive(Debug, Clone)]
pub struct VariableAccess {
    /// Variable name/path
    pub name: String,
    /// The value at access time
    pub value: String,
    /// The type of the value
    pub value_type: String,
    /// Line number where accessed
    pub line: u32,
    /// Column where accessed
    pub column: u32,
}

/// Information about a loop iteration.
#[derive(Debug, Clone)]
pub struct LoopInfo {
    /// Loop variable name
    pub variable: String,
    /// Collection being iterated
    pub collection: String,
    /// Number of iterations
    pub iteration_count: usize,
    /// Source range of the for block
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

/// Internal rendering context for tracking state.
struct RenderContext<'a> {
    context: &'a Value,
    variables_used: Vec<String>,
    branches_taken: Vec<BranchInfo>,
    variable_accesses: Vec<VariableAccess>,
    loop_iterations: Vec<LoopInfo>,
    warnings: Vec<String>,
    current_line: u32,
}

impl<'a> RenderContext<'a> {
    fn new(context: &'a Value) -> Self {
        Self {
            context,
            variables_used: Vec::new(),
            branches_taken: Vec::new(),
            variable_accesses: Vec::new(),
            loop_iterations: Vec::new(),
            warnings: Vec::new(),
            current_line: 0,
        }
    }

    fn record_variable_access(&mut self, name: &str, value: &Value, line: u32, column: u32) {
        self.variable_accesses.push(VariableAccess {
            name: name.to_string(),
            value: format_value(value),
            value_type: value_type(value),
            line,
            column,
        });
    }
}

/// Format a JSON value for display.
fn format_value(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(arr) => format!("[{} items]", arr.len()),
        Value::Object(obj) => format!("{{{} properties}}", obj.len()),
    }
}

/// Get the type name of a JSON value.
fn value_type(value: &Value) -> String {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
    .to_string()
}

/// Render a template with the given context.
pub fn render(template: &str, context: &Value) -> Result<RenderResult, TemplateError> {
    let mut ctx = RenderContext::new(context);
    let output = render_internal(template, &mut ctx)?;

    Ok(RenderResult {
        output,
        variables_used: ctx.variables_used,
        branches_taken: ctx.branches_taken,
        warnings: ctx.warnings,
        variable_accesses: ctx.variable_accesses,
        loop_iterations: ctx.loop_iterations,
    })
}

fn render_internal(template: &str, ctx: &mut RenderContext) -> Result<String, TemplateError> {
    let mut output = String::new();
    let lines: Vec<&str> = template.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        ctx.current_line = i as u32;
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
            let (new_i, block_output) = process_control_block(&lines, i, ctx)?;
            output.push_str(&block_output);
            i = new_i;
            continue;
        }

        // Process variable interpolations
        let processed_line = interpolate_variables(line, ctx, i as u32)?;
        output.push_str(&processed_line);
        output.push('\n');

        i += 1;
    }

    // Remove trailing newline if present
    if output.ends_with('\n') {
        output.pop();
    }

    Ok(output)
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
        (
            AnnotationKind::Condition,
            parts.get(1).map(|s| s.to_string()),
        )
    } else if parts[0].starts_with("breakpoint") || parts[0].starts_with("BREAKPOINT") {
        (
            AnnotationKind::Breakpoint,
            parts.get(1).map(|s| s.to_string()),
        )
    } else if parts[0].starts_with("provider") {
        (
            AnnotationKind::Provider,
            parts.get(1).map(|s| s.to_string()),
        )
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

fn interpolate_variables(
    line: &str,
    ctx: &mut RenderContext,
    line_num: u32,
) -> Result<String, TemplateError> {
    let mut result = String::new();
    let mut chars = line.chars().peekable();
    let mut column: u32 = 0;

    while let Some(c) = chars.next() {
        if c == '{' && chars.peek() == Some(&'{') {
            chars.next(); // consume second {
            let var_start_col = column;
            column += 2;

            // Find closing }}
            let mut var_name = String::new();
            let mut found_close = false;

            while let Some(c) = chars.next() {
                column += 1;
                if c == '}' && chars.peek() == Some(&'}') {
                    chars.next(); // consume second }
                    column += 1;
                    found_close = true;
                    break;
                }
                var_name.push(c);
            }

            if !found_close {
                return Err(TemplateError::UnclosedBlock("{{".to_string()));
            }

            let var_name = var_name.trim();
            ctx.variables_used.push(var_name.to_string());

            // Look up variable in context
            let value = get_value_by_path(ctx.context, var_name)
                .ok_or_else(|| TemplateError::MissingVariable(var_name.to_string()))?;

            // Record access for debugging
            ctx.record_variable_access(var_name, value, line_num, var_start_col);

            match value {
                Value::String(s) => result.push_str(s),
                Value::Number(n) => result.push_str(&n.to_string()),
                Value::Bool(b) => result.push_str(&b.to_string()),
                Value::Null => result.push_str("null"),
                _ => result.push_str(&value.to_string()),
            }
        } else {
            result.push(c);
            column += 1;
        }
    }

    Ok(result)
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
    ctx: &mut RenderContext,
) -> Result<(usize, String), TemplateError> {
    let line = lines[start].trim();

    // Parse {% if condition %}
    if let Some(condition) = line
        .strip_prefix("{%")
        .and_then(|s| s.strip_suffix("%}"))
        .map(|s| s.trim())
        .and_then(|s| s.strip_prefix("if "))
    {
        return process_if_block(lines, start, condition.trim(), ctx);
    }

    // Parse {% for item in collection %}
    if let Some(for_expr) = line
        .strip_prefix("{%")
        .and_then(|s| s.strip_suffix("%}"))
        .map(|s| s.trim())
        .and_then(|s| s.strip_prefix("for "))
    {
        return process_for_block(lines, start, for_expr.trim(), ctx);
    }

    // Unknown control block - skip line
    Ok((start + 1, String::new()))
}

fn process_if_block(
    lines: &[&str],
    start: usize,
    condition: &str,
    ctx: &mut RenderContext,
) -> Result<(usize, String), TemplateError> {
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
    let (condition_result, evaluated_value) = evaluate_condition(condition, ctx.context);

    let branch_executed = if condition_result {
        "if"
    } else if !else_content.is_empty() {
        "else"
    } else {
        "none"
    };

    ctx.branches_taken.push(BranchInfo {
        condition: condition.to_string(),
        taken: condition_result,
        range: TextRange::new(start as u32, 0, i as u32, 0),
        condition_line: start as u32,
        evaluated_value: Some(evaluated_value),
        branch_executed: branch_executed.to_string(),
    });

    let content = if condition_result {
        &if_content
    } else {
        &else_content
    };

    // Recursively render the chosen branch
    let mut output = String::new();
    if !content.is_empty() {
        output = render_internal(content, ctx)?;
        output.push('\n');
    }

    Ok((i + 1, output))
}

fn process_for_block(
    lines: &[&str],
    start: usize,
    for_expr: &str,
    ctx: &mut RenderContext,
) -> Result<(usize, String), TemplateError> {
    // Parse "item in collection"
    let parts: Vec<&str> = for_expr.split(" in ").collect();
    if parts.len() != 2 {
        return Err(TemplateError::InvalidExpression(format!(
            "Invalid for expression: {}",
            for_expr
        )));
    }

    let var_name = parts[0].trim();
    let collection_name = parts[1].trim();

    // Find endfor
    let mut i = start + 1;
    let mut depth = 1;
    let mut loop_content = String::new();

    while i < lines.len() && depth > 0 {
        let line = lines[i].trim();

        if line.contains("{% endfor %}") {
            depth -= 1;
            if depth == 0 {
                break;
            }
        } else if line.contains("{% for ") {
            depth += 1;
        }

        if depth > 0 {
            loop_content.push_str(lines[i]);
            loop_content.push('\n');
        }

        i += 1;
    }

    // Get collection value
    let collection = get_value_by_path(ctx.context, collection_name);
    let items = match collection {
        Some(Value::Array(arr)) => arr.clone(),
        Some(_) => {
            return Err(TemplateError::InvalidExpression(format!(
                "{} is not an array",
                collection_name
            )));
        }
        None => {
            return Err(TemplateError::MissingVariable(collection_name.to_string()));
        }
    };

    // Record loop info
    ctx.loop_iterations.push(LoopInfo {
        variable: var_name.to_string(),
        collection: collection_name.to_string(),
        iteration_count: items.len(),
        range: TextRange::new(start as u32, 0, i as u32, 0),
    });

    // Iterate and render
    let mut output = String::new();
    for item in &items {
        // Create a new context with the loop variable
        let loop_context = match ctx.context {
            Value::Object(map) => {
                let mut new_map = map.clone();
                new_map.insert(var_name.to_string(), item.clone());
                Value::Object(new_map)
            }
            _ => ctx.context.clone(),
        };

        let mut inner_ctx = RenderContext::new(&loop_context);
        let rendered = render_internal(&loop_content, &mut inner_ctx)?;
        output.push_str(&rendered);
        output.push('\n');

        // Merge tracking info
        ctx.variables_used.extend(inner_ctx.variables_used);
        ctx.variable_accesses.extend(inner_ctx.variable_accesses);
        ctx.branches_taken.extend(inner_ctx.branches_taken);
        ctx.loop_iterations.extend(inner_ctx.loop_iterations);
    }

    Ok((i + 1, output))
}

fn evaluate_condition(condition: &str, context: &Value) -> (bool, String) {
    // Handle comparison operators
    if let Some((left, right)) = condition.split_once("==") {
        let left_val = get_condition_value(left.trim(), context);
        let right_val = get_condition_value(right.trim(), context);
        let result = left_val == right_val;
        return (
            result,
            format!("{} == {} → {}", left_val, right_val, result),
        );
    }

    if let Some((left, right)) = condition.split_once("!=") {
        let left_val = get_condition_value(left.trim(), context);
        let right_val = get_condition_value(right.trim(), context);
        let result = left_val != right_val;
        return (
            result,
            format!("{} != {} → {}", left_val, right_val, result),
        );
    }

    // Handle negation
    if let Some(inner) = condition
        .strip_prefix("not ")
        .or_else(|| condition.strip_prefix("!"))
    {
        let (inner_result, _) = evaluate_condition(inner.trim(), context);
        let result = !inner_result;
        return (result, format!("not {} → {}", inner.trim(), result));
    }

    // Simple truthy check
    if let Some(value) = get_value_by_path(context, condition) {
        let result = match value {
            Value::Bool(b) => *b,
            Value::Null => false,
            Value::String(s) => !s.is_empty(),
            Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(false),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
        };
        (
            result,
            format!("{} = {} → {}", condition, format_value(value), result),
        )
    } else {
        (false, format!("{} = undefined → false", condition))
    }
}

fn get_condition_value(expr: &str, context: &Value) -> String {
    // Check if it's a string literal
    if (expr.starts_with('"') && expr.ends_with('"'))
        || (expr.starts_with('\'') && expr.ends_with('\''))
    {
        return expr[1..expr.len() - 1].to_string();
    }

    // Check if it's a number
    if let Ok(n) = expr.parse::<f64>() {
        return n.to_string();
    }

    // Check if it's a boolean literal
    if expr == "true" {
        return "true".to_string();
    }
    if expr == "false" {
        return "false".to_string();
    }

    // Otherwise it's a variable path
    if let Some(value) = get_value_by_path(context, expr) {
        format_value(value)
    } else {
        "undefined".to_string()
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
        assert_eq!(result.variable_accesses.len(), 1);
        assert_eq!(result.variable_accesses[0].value, "World");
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
        assert_eq!(result.branches_taken.len(), 1);
        assert!(result.branches_taken[0].taken);
        assert_eq!(result.branches_taken[0].branch_executed, "if");

        let context_false = json!({ "show_greeting": false });
        let result_false = render(template, &context_false).unwrap();
        assert!(!result_false.output.contains("Hello!"));
        assert!(!result_false.branches_taken[0].taken);
    }

    #[test]
    fn test_if_else_block() {
        let template = "{% if formal %}\nDear Sir,\n{% else %}\nHey!\n{% endif %}";

        let formal = json!({ "formal": true });
        let result = render(template, &formal).unwrap();
        assert!(result.output.contains("Dear Sir"));
        assert_eq!(result.branches_taken[0].branch_executed, "if");

        let casual = json!({ "formal": false });
        let result = render(template, &casual).unwrap();
        assert!(result.output.contains("Hey!"));
        assert_eq!(result.branches_taken[0].branch_executed, "else");
    }

    #[test]
    fn test_for_loop() {
        let template = "{% for item in items %}\n- {{ item }}\n{% endfor %}";
        let context = json!({ "items": ["apple", "banana", "cherry"] });
        let result = render(template, &context).unwrap();
        assert!(result.output.contains("apple"));
        assert!(result.output.contains("banana"));
        assert!(result.output.contains("cherry"));
        assert_eq!(result.loop_iterations.len(), 1);
        assert_eq!(result.loop_iterations[0].iteration_count, 3);
    }

    #[test]
    fn test_comparison_condition() {
        let template = "{% if status == \"active\" %}\nActive!\n{% endif %}";
        let context = json!({ "status": "active" });
        let result = render(template, &context).unwrap();
        assert!(result.output.contains("Active!"));
        assert!(result.branches_taken[0]
            .evaluated_value
            .as_ref()
            .unwrap()
            .contains("=="));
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

    // ==========================================
    // Branch Coverage Tests
    // ==========================================

    #[test]
    fn test_nested_if_blocks() {
        let template = r#"{% if outer %}
{% if inner %}
Both true
{% endif %}
{% endif %}"#;

        // Both true
        let ctx = json!({ "outer": true, "inner": true });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Both true"));
        assert_eq!(result.branches_taken.len(), 2);
        assert!(result.branches_taken.iter().all(|b| b.taken));

        // Outer true, inner false
        let ctx = json!({ "outer": true, "inner": false });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Both true"));
        assert!(result.branches_taken[0].taken);
        assert!(!result.branches_taken[1].taken);

        // Outer false - inner not evaluated
        let ctx = json!({ "outer": false, "inner": true });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Both true"));
        assert_eq!(result.branches_taken.len(), 1);
        assert!(!result.branches_taken[0].taken);
    }

    #[test]
    fn test_sequential_if_blocks() {
        let template = r#"{% if a %}
A is true
{% endif %}
{% if b %}
B is true
{% endif %}
{% if c %}
C is true
{% endif %}"#;

        let ctx = json!({ "a": true, "b": false, "c": true });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("A is true"));
        assert!(!result.output.contains("B is true"));
        assert!(result.output.contains("C is true"));
        assert_eq!(result.branches_taken.len(), 3);
        assert!(result.branches_taken[0].taken);
        assert!(!result.branches_taken[1].taken);
        assert!(result.branches_taken[2].taken);
    }

    #[test]
    fn test_negation_condition() {
        let template = r#"{% if not disabled %}
Feature enabled
{% endif %}"#;

        let ctx = json!({ "disabled": false });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Feature enabled"));
        assert!(result.branches_taken[0].taken);
        assert!(result.branches_taken[0]
            .evaluated_value
            .as_ref()
            .unwrap()
            .contains("not"));

        let ctx = json!({ "disabled": true });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Feature enabled"));
        assert!(!result.branches_taken[0].taken);
    }

    #[test]
    fn test_bang_negation() {
        let template = r#"{% if !hidden %}
Visible content
{% endif %}"#;

        let ctx = json!({ "hidden": false });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Visible content"));

        let ctx = json!({ "hidden": true });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Visible content"));
    }

    #[test]
    fn test_not_equal_condition() {
        let template = r#"{% if status != "inactive" %}
Service running
{% endif %}"#;

        let ctx = json!({ "status": "active" });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Service running"));
        assert!(result.branches_taken[0]
            .evaluated_value
            .as_ref()
            .unwrap()
            .contains("!="));

        let ctx = json!({ "status": "inactive" });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Service running"));
    }

    #[test]
    fn test_undefined_condition_variable() {
        let template = r#"{% if undefined_var %}
Should not appear
{% else %}
Fallback content
{% endif %}"#;

        let ctx = json!({});
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Should not appear"));
        assert!(result.output.contains("Fallback content"));
        assert!(!result.branches_taken[0].taken);
        assert_eq!(result.branches_taken[0].branch_executed, "else");
        assert!(result.branches_taken[0]
            .evaluated_value
            .as_ref()
            .unwrap()
            .contains("undefined"));
    }

    #[test]
    fn test_empty_string_condition() {
        let template = r#"{% if message %}
Has message: {{ message }}
{% else %}
No message
{% endif %}"#;

        let ctx = json!({ "message": "Hello" });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Has message: Hello"));
        assert!(result.branches_taken[0].taken);

        let ctx = json!({ "message": "" });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("No message"));
        assert!(!result.branches_taken[0].taken);
    }

    #[test]
    fn test_numeric_condition() {
        let template = r#"{% if count %}
Count is non-zero
{% endif %}"#;

        let ctx = json!({ "count": 5 });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Count is non-zero"));

        let ctx = json!({ "count": 0 });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Count is non-zero"));
    }

    #[test]
    fn test_array_condition() {
        let template = r#"{% if items %}
Has items
{% else %}
Empty list
{% endif %}"#;

        let ctx = json!({ "items": ["a", "b"] });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Has items"));

        let ctx = json!({ "items": [] });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Empty list"));
    }

    #[test]
    fn test_null_condition() {
        let template = r#"{% if value %}
Has value
{% else %}
Null value
{% endif %}"#;

        let ctx = json!({ "value": null });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Null value"));
        assert!(!result.branches_taken[0].taken);
    }

    // ==========================================
    // Loop Coverage Tests
    // ==========================================

    #[test]
    fn test_empty_loop() {
        let template = r#"{% for item in items %}
- {{ item }}
{% endfor %}
Done"#;

        let ctx = json!({ "items": [] });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Done"));
        assert!(!result.output.contains("-"));
        assert_eq!(result.loop_iterations.len(), 1);
        assert_eq!(result.loop_iterations[0].iteration_count, 0);
    }

    #[test]
    fn test_nested_loops() {
        let template = r#"{% for group in groups %}
Group: {{ group.name }}
{% for member in group.members %}
  - {{ member }}
{% endfor %}
{% endfor %}"#;

        let ctx = json!({
            "groups": [
                { "name": "A", "members": ["Alice", "Amy"] },
                { "name": "B", "members": ["Bob"] }
            ]
        });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Group: A"));
        assert!(result.output.contains("Group: B"));
        assert!(result.output.contains("Alice"));
        assert!(result.output.contains("Amy"));
        assert!(result.output.contains("Bob"));
        // Outer loop + 2 inner loops (one per group)
        assert_eq!(result.loop_iterations.len(), 3);
    }

    #[test]
    fn test_loop_with_conditional() {
        let template = r#"{% for task in tasks %}
{% if task.urgent %}
[URGENT] {{ task.name }}
{% else %}
{{ task.name }}
{% endif %}
{% endfor %}"#;

        let ctx = json!({
            "tasks": [
                { "name": "Fix bug", "urgent": true },
                { "name": "Update docs", "urgent": false },
                { "name": "Deploy", "urgent": true }
            ]
        });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("[URGENT] Fix bug"));
        assert!(result.output.contains("Update docs"));
        assert!(!result.output.contains("[URGENT] Update docs"));
        assert!(result.output.contains("[URGENT] Deploy"));
        // 3 branches (one per loop iteration)
        assert_eq!(result.branches_taken.len(), 3);
        assert!(result.branches_taken[0].taken); // urgent
        assert!(!result.branches_taken[1].taken); // not urgent
        assert!(result.branches_taken[2].taken); // urgent
    }

    #[test]
    fn test_loop_with_object_items() {
        let template = r#"{% for user in users %}
{{ user.name }} ({{ user.role }})
{% endfor %}"#;

        let ctx = json!({
            "users": [
                { "name": "Alice", "role": "admin" },
                { "name": "Bob", "role": "user" }
            ]
        });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Alice (admin)"));
        assert!(result.output.contains("Bob (user)"));
    }

    // ==========================================
    // Variable Access Coverage Tests
    // ==========================================

    #[test]
    fn test_multiple_accesses_same_variable() {
        let template = r#"First: {{ name }}
Second: {{ name }}
Third: {{ name }}"#;

        let ctx = json!({ "name": "Test" });
        let result = render(template, &ctx).unwrap();
        assert_eq!(result.variable_accesses.len(), 3);
        assert!(result.variable_accesses.iter().all(|v| v.name == "name"));
        assert!(result.variable_accesses.iter().all(|v| v.value == "Test"));
    }

    #[test]
    fn test_variable_type_tracking() {
        let template = r#"String: {{ s }}
Number: {{ n }}
Bool: {{ b }}
Null: {{ null_val }}"#;

        let ctx = json!({
            "s": "hello",
            "n": 42,
            "b": true,
            "null_val": null
        });
        let result = render(template, &ctx).unwrap();
        assert_eq!(result.variable_accesses.len(), 4);

        let find_access = |name: &str| {
            result
                .variable_accesses
                .iter()
                .find(|v| v.name == name)
                .unwrap()
        };
        assert_eq!(find_access("s").value_type, "string");
        assert_eq!(find_access("n").value_type, "number");
        assert_eq!(find_access("b").value_type, "boolean");
        assert_eq!(find_access("null_val").value_type, "null");
    }

    #[test]
    fn test_deeply_nested_variable() {
        let template = "Value: {{ a.b.c.d }}";
        let ctx = json!({
            "a": { "b": { "c": { "d": "deep" } } }
        });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Value: deep"));
        assert_eq!(result.variable_accesses[0].name, "a.b.c.d");
    }

    // ==========================================
    // Combined Scenario Coverage Tests
    // ==========================================

    #[test]
    fn test_branch_inside_branch() {
        let template = r#"{% if level1 %}
Level 1 entered
{% if level2 %}
Level 2 entered
{% else %}
Level 2 else
{% endif %}
{% else %}
Level 1 else
{% endif %}"#;

        // Test all branch combinations
        let ctx = json!({ "level1": true, "level2": true });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Level 1 entered"));
        assert!(result.output.contains("Level 2 entered"));
        assert_eq!(result.branches_taken[0].branch_executed, "if");
        assert_eq!(result.branches_taken[1].branch_executed, "if");

        let ctx = json!({ "level1": true, "level2": false });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Level 2 else"));
        assert_eq!(result.branches_taken[1].branch_executed, "else");

        let ctx = json!({ "level1": false, "level2": true });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Level 1 else"));
        assert!(!result.output.contains("Level 2"));
        assert_eq!(result.branches_taken.len(), 1); // Only outer branch evaluated
    }

    #[test]
    fn test_comparison_with_numbers() {
        let template = r#"{% if value == 42 %}
Found the answer
{% endif %}"#;

        let ctx = json!({ "value": 42 });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Found the answer"));

        let ctx = json!({ "value": 0 });
        let result = render(template, &ctx).unwrap();
        assert!(!result.output.contains("Found the answer"));
    }

    #[test]
    fn test_comparison_with_boolean_literals() {
        let template = r#"{% if enabled == true %}
Enabled
{% endif %}
{% if disabled == false %}
Also shown
{% endif %}"#;

        let ctx = json!({ "enabled": true, "disabled": false });
        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Enabled"));
        assert!(result.output.contains("Also shown"));
    }

    #[test]
    fn test_complex_template() {
        let template = r#"// @rule RULE:GREETING
Hello {{ user.name }},

{% if user.premium %}
Thank you for being a premium member!
{% endif %}

Your tasks:
{% for task in tasks %}
{% if task.priority == "high" %}
[!] {{ task.title }}
{% else %}
- {{ task.title }}
{% endif %}
{% endfor %}

{% if not tasks %}
No tasks for today!
{% endif %}

Best regards"#;

        let ctx = json!({
            "user": { "name": "Alice", "premium": true },
            "tasks": [
                { "title": "Review PR", "priority": "high" },
                { "title": "Update docs", "priority": "low" },
                { "title": "Fix bug", "priority": "high" }
            ]
        });

        let result = render(template, &ctx).unwrap();
        assert!(result.output.contains("Hello Alice"));
        assert!(result
            .output
            .contains("Thank you for being a premium member"));
        assert!(result.output.contains("[!] Review PR"));
        assert!(result.output.contains("- Update docs"));
        assert!(result.output.contains("[!] Fix bug"));
        assert!(!result.output.contains("No tasks for today"));

        // Verify tracking
        assert!(result.variables_used.contains(&"user.name".to_string()));
        assert!(result.loop_iterations.len() == 1);
        assert!(result.loop_iterations[0].iteration_count == 3);
        // 1 premium branch + 3 task branches + 1 empty tasks check
        assert!(result.branches_taken.len() >= 4);
    }

    #[test]
    fn test_unclosed_variable_error() {
        let template = "Hello {{ name";
        let ctx = json!({ "name": "World" });
        let result = render(template, &ctx);
        assert!(matches!(result, Err(TemplateError::UnclosedBlock(_))));
    }

    #[test]
    fn test_invalid_for_expression_error() {
        let template = "{% for item %}content{% endfor %}";
        let ctx = json!({});
        let result = render(template, &ctx);
        assert!(matches!(result, Err(TemplateError::InvalidExpression(_))));
    }

    #[test]
    fn test_non_array_loop_error() {
        let template = r#"{% for item in items %}
{{ item }}
{% endfor %}"#;
        let ctx = json!({ "items": "not an array" });
        let result = render(template, &ctx);
        assert!(matches!(result, Err(TemplateError::InvalidExpression(_))));
    }

    #[test]
    fn test_branch_info_line_tracking() {
        let template = r#"Line 0
{% if condition %}
Content
{% endif %}
Line 4"#;

        let ctx = json!({ "condition": true });
        let result = render(template, &ctx).unwrap();
        // The if block starts at line 1
        assert_eq!(result.branches_taken[0].condition_line, 1);
        assert_eq!(result.branches_taken[0].range.start_line, 1);
    }
}
