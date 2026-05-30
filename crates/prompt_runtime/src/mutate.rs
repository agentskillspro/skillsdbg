//! Mutation engine for structured prompts.
//!
//! Defines mutation operators over a prompt's annotations and template control
//! flow, generates one mutant per applicable site, and scores a test suite (a set
//! of input contexts) by how many mutants it *kills* via an [`Oracle`].
//!
//! The same mutants double as **seeded defects** for evaluating the LLM linter
//! (RQ3): each mutant is a known, localized fault with a label (its operator).

use std::collections::BTreeMap;

use prompt_ir::PromptIR;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::diff::{behavior_signature, Oracle, TraceOracle};
use crate::RuntimeResult;

/// A mutation operator. Each names a localized, behavior-relevant fault class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MutationOperator {
    /// Delete a `// @rule` annotation.
    DropRule,
    /// Delete a `// @condition` annotation.
    DropCondition,
    /// Negate a `{% if %}` condition.
    NegateCondition,
    /// Swap two consecutive `// @rule` annotations (reordering).
    SwapRules,
    /// Change a rule's `priority=` attribute value.
    ChangePriority,
    /// Change an annotation's `category=` attribute value.
    ChangeCategory,
}

impl MutationOperator {
    pub fn as_str(&self) -> &'static str {
        match self {
            MutationOperator::DropRule => "DropRule",
            MutationOperator::DropCondition => "DropCondition",
            MutationOperator::NegateCondition => "NegateCondition",
            MutationOperator::SwapRules => "SwapRules",
            MutationOperator::ChangePriority => "ChangePriority",
            MutationOperator::ChangeCategory => "ChangeCategory",
        }
    }
}

/// A single generated mutant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mutant {
    /// Stable id, e.g. `NegateCondition@L5`.
    pub id: String,
    pub operator: MutationOperator,
    pub description: String,
    /// 0-based source line the mutation targets.
    pub line: u32,
    /// The full mutated prompt source.
    pub source: String,
}

/// Negate a template condition expression.
fn negate_condition(cond: &str) -> String {
    let c = cond.trim();
    if let Some(rest) = c.strip_prefix("not ") {
        return rest.trim().to_string();
    }
    if let Some(rest) = c.strip_prefix('!') {
        return rest.trim().to_string();
    }
    if c.contains("==") {
        return c.replacen("==", "!=", 1);
    }
    if c.contains("!=") {
        return c.replacen("!=", "==", 1);
    }
    format!("not {c}")
}

/// Parse an `// @kind ID attr=val ...` annotation line into its leading whitespace,
/// kind keyword, and the remainder, if it is an annotation.
fn annotation_parts(line: &str) -> Option<(&str, String, &str)> {
    let indent_len = line.len() - line.trim_start().len();
    let (indent, rest) = line.split_at(indent_len);
    let rest = rest.strip_prefix("// @")?;
    let kind = rest.split_whitespace().next()?.to_lowercase();
    Some((indent, kind, rest))
}

fn is_rule_line(line: &str) -> bool {
    matches!(annotation_parts(line), Some((_, k, _)) if k.starts_with("rule"))
}

fn is_condition_line(line: &str) -> bool {
    matches!(annotation_parts(line), Some((_, k, _)) if k.starts_with("condition"))
}

/// Rebuild a source string from lines (newline-joined, no trailing newline) to
/// match how templates are typically stored.
fn join(lines: &[String]) -> String {
    lines.join("\n")
}

/// Replace the `key=value` attribute on an annotation line, or append it if absent.
fn set_attribute(line: &str, key: &str, value: &str) -> String {
    let mut tokens: Vec<String> = line.split_whitespace().map(|s| s.to_string()).collect();
    let mut replaced = false;
    for tok in tokens.iter_mut() {
        if tok.starts_with(&format!("{key}=")) {
            *tok = format!("{key}={value}");
            replaced = true;
        }
    }
    if !replaced {
        tokens.push(format!("{key}={value}"));
    }
    let indent_len = line.len() - line.trim_start().len();
    format!("{}{}", &line[..indent_len], tokens.join(" "))
}

/// Generate all mutants for a prompt. One mutant per applicable operator site.
pub fn generate_mutants(template: &str) -> Vec<Mutant> {
    let lines: Vec<String> = template.lines().map(|s| s.to_string()).collect();
    let mut mutants = Vec::new();

    let mut push = |op: MutationOperator, line: u32, desc: String, new_lines: Vec<String>| {
        mutants.push(Mutant {
            id: format!("{}@L{}", op.as_str(), line + 1),
            operator: op,
            description: desc,
            line,
            source: join(&new_lines),
        });
    };

    // Per-line operators.
    for (i, line) in lines.iter().enumerate() {
        let li = i as u32;

        if is_rule_line(line) {
            // DropRule
            let mut m = lines.clone();
            m.remove(i);
            push(
                MutationOperator::DropRule,
                li,
                format!("drop rule annotation: {}", line.trim()),
                m,
            );

            // ChangePriority (only if a priority attribute exists)
            if line.contains("priority=") {
                let mut m = lines.clone();
                let cur = line
                    .split_whitespace()
                    .find_map(|t| t.strip_prefix("priority="))
                    .and_then(|v| v.parse::<i64>().ok())
                    .unwrap_or(0);
                m[i] = set_attribute(line, "priority", &(cur + 1000).to_string());
                push(
                    MutationOperator::ChangePriority,
                    li,
                    "bump rule priority by 1000".to_string(),
                    m,
                );
            }
        }

        if is_condition_line(line) {
            let mut m = lines.clone();
            m.remove(i);
            push(
                MutationOperator::DropCondition,
                li,
                format!("drop condition annotation: {}", line.trim()),
                m,
            );
        }

        if annotation_parts(line).is_some() && line.contains("category=") {
            let mut m = lines.clone();
            m[i] = set_attribute(line, "category", "__mutated__");
            push(
                MutationOperator::ChangeCategory,
                li,
                "change annotation category".to_string(),
                m,
            );
        }

        // NegateCondition on `{% if COND %}`
        if let Some(inner) = line
            .trim()
            .strip_prefix("{%")
            .and_then(|s| s.strip_suffix("%}"))
        {
            if let Some(cond) = inner.trim().strip_prefix("if ") {
                let indent_len = line.len() - line.trim_start().len();
                let mut m = lines.clone();
                m[i] = format!(
                    "{}{{% if {} %}}",
                    &line[..indent_len],
                    negate_condition(cond)
                );
                push(
                    MutationOperator::NegateCondition,
                    li,
                    format!("negate condition: {}", cond.trim()),
                    m,
                );
            }
        }
    }

    // SwapRules: swap each consecutive pair of rule annotation lines (in order of
    // appearance), which reorders rule precedence as seen by the model.
    let rule_indices: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| is_rule_line(l))
        .map(|(i, _)| i)
        .collect();
    for w in rule_indices.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mut m = lines.clone();
        m.swap(a, b);
        mutants.push(Mutant {
            id: format!("SwapRules@L{}-{}", a + 1, b + 1),
            operator: MutationOperator::SwapRules,
            description: format!("swap rules at lines {} and {}", a + 1, b + 1),
            line: a as u32,
            source: join(&m),
        });
    }

    mutants
}

/// Per-operator kill statistics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OperatorStats {
    pub total: usize,
    pub killed: usize,
}

/// The status of a single mutant under a test suite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutantStatus {
    pub id: String,
    pub operator: MutationOperator,
    pub description: String,
    pub line: u32,
    pub killed: bool,
}

/// Result of running a test suite against all mutants.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationReport {
    pub uri: String,
    pub num_inputs: usize,
    pub total_mutants: usize,
    pub killed: usize,
    pub survived: usize,
    pub mutation_score: f64,
    pub by_operator: BTreeMap<String, OperatorStats>,
    /// Mutants the suite failed to kill (coverage gaps or likely-equivalent).
    pub survivors: Vec<MutantStatus>,
}

/// Run mutation testing: generate mutants and score how many the `contexts` kill,
/// using the given oracle. Deterministic and provider-free with [`TraceOracle`].
pub fn run_mutation_testing(
    original_ir: &PromptIR,
    template: &str,
    contexts: &[Value],
    oracle: &dyn Oracle,
) -> RuntimeResult<MutationReport> {
    let default = [json!({})];
    let contexts: &[Value] = if contexts.is_empty() {
        &default
    } else {
        contexts
    };

    // Baseline behavior of the original on each context.
    let baseline: Vec<_> = contexts
        .iter()
        .map(|c| behavior_signature(original_ir, template, c))
        .collect::<RuntimeResult<_>>()?;

    let mutants = generate_mutants(template);
    let mut by_operator: BTreeMap<String, OperatorStats> = BTreeMap::new();
    let mut survivors = Vec::new();
    let mut killed_count = 0;

    for mutant in &mutants {
        let mutant_ir = prompt_template::build_ir(&mutant.source, &original_ir.uri, 1);
        let mut killed = false;
        for (i, ctx) in contexts.iter().enumerate() {
            // A render error on the mutant counts as a kill (the fault is observable).
            match behavior_signature(&mutant_ir, &mutant.source, ctx) {
                Ok(sig) => {
                    if oracle.killed(&baseline[i], &sig) {
                        killed = true;
                        break;
                    }
                }
                Err(_) => {
                    killed = true;
                    break;
                }
            }
        }

        let stats = by_operator
            .entry(mutant.operator.as_str().to_string())
            .or_default();
        stats.total += 1;
        if killed {
            stats.killed += 1;
            killed_count += 1;
        } else {
            survivors.push(MutantStatus {
                id: mutant.id.clone(),
                operator: mutant.operator,
                description: mutant.description.clone(),
                line: mutant.line,
                killed: false,
            });
        }
    }

    let total = mutants.len();
    let mutation_score = if total == 0 {
        1.0
    } else {
        killed_count as f64 / total as f64
    };

    Ok(MutationReport {
        uri: original_ir.uri.clone(),
        num_inputs: contexts.len(),
        total_mutants: total,
        killed: killed_count,
        survived: total - killed_count,
        mutation_score,
        by_operator,
        survivors,
    })
}

/// Convenience: run mutation testing with the default deterministic oracle.
pub fn run_mutation_testing_default(
    original_ir: &PromptIR,
    template: &str,
    contexts: &[Value],
) -> RuntimeResult<MutationReport> {
    run_mutation_testing(original_ir, template, contexts, &TraceOracle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use prompt_template::build_ir;
    use serde_json::json;

    const T: &str = "// @rule RULE:A category=style\nhello\n{% if admin %}\n// @condition CONDITION:X\n// @rule RULE:B priority=5\nadmin only\n{% else %}\n// @rule RULE:C\nguest\n{% endif %}";

    #[test]
    fn test_negate_condition_helper() {
        assert_eq!(negate_condition("admin"), "not admin");
        assert_eq!(negate_condition("not admin"), "admin");
        assert_eq!(negate_condition("a == b"), "a != b");
        assert_eq!(negate_condition("a != b"), "a == b");
    }

    #[test]
    fn test_generate_mutants_covers_operators() {
        let mutants = generate_mutants(T);
        let ops: std::collections::BTreeSet<_> =
            mutants.iter().map(|m| m.operator.as_str()).collect();
        assert!(ops.contains("DropRule"));
        assert!(ops.contains("DropCondition"));
        assert!(ops.contains("NegateCondition"));
        assert!(ops.contains("ChangePriority"));
        assert!(ops.contains("ChangeCategory"));
        assert!(ops.contains("SwapRules"));
        // Every mutant must itself be a parseable prompt (build_ir never panics).
        for m in &mutants {
            let _ = build_ir(&m.source, "file:///m", 1);
        }
    }

    #[test]
    fn test_oracle_ablation_delta_on_annotation_only_mutation() {
        use crate::diff::OutputOracle;
        // Two top-level rules; dropping one leaves the rendered prompt unchanged
        // (annotations are stripped from output) but changes the covered-rule set.
        let t = "// @rule RULE:A\n// @rule RULE:B\nhello";
        let ir = build_ir(t, "file:///t", 1);
        let ctxs = [json!({})];
        let trace = run_mutation_testing(&ir, t, &ctxs, &TraceOracle).unwrap();
        let output = run_mutation_testing(&ir, t, &ctxs, &OutputOracle).unwrap();
        // The structural oracle kills DropRule mutants the output oracle cannot see.
        assert!(
            trace.killed > output.killed,
            "trace={} output={}",
            trace.killed,
            output.killed
        );
    }

    #[test]
    fn test_change_priority_now_observable() {
        // Two same-category rules: LOW(1) is shadowed by HIGH(9). Bumping LOW's
        // priority makes it the category winner, changing the applied-rule set, so a
        // ChangePriority mutant is now killed (was equivalent before resolution).
        let t = "// @rule RULE:LOW category=style priority=1\n// @rule RULE:HIGH category=style priority=9\nhi";
        let ir = build_ir(t, "file:///t", 1);
        let report = run_mutation_testing_default(&ir, t, &[json!({})]).unwrap();
        let cp = report
            .by_operator
            .get("ChangePriority")
            .expect("ChangePriority op");
        assert!(
            cp.killed >= 1,
            "expected >=1 ChangePriority kill, got {}",
            cp.killed
        );
    }

    #[test]
    fn test_mutation_score_improves_with_coverage() {
        let ir = build_ir(T, "file:///t", 1);

        // A single admin context cannot reach the else branch's rule, so some
        // mutants survive.
        let partial = run_mutation_testing_default(&ir, T, &[json!({"admin": true})]).unwrap();

        // Exercising both branches kills strictly more (or equal) mutants.
        let full = run_mutation_testing_default(
            &ir,
            T,
            &[json!({"admin": true}), json!({"admin": false})],
        )
        .unwrap();

        assert!(full.total_mutants > 0);
        assert!(full.killed >= partial.killed);
        assert!(full.mutation_score >= partial.mutation_score);
        assert_eq!(full.killed + full.survived, full.total_mutants);
    }
}
