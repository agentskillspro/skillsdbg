//! Deterministic static analysis over the prompt IR.
//!
//! Currently detects **unreachable (always-shadowed) rules**: a categorized rule that
//! can never win its category because a same-category rule with strictly higher
//! priority is rendered in every context where it is. Provider-free and reproducible,
//! complementing the LLM linter's heuristic conflict detection.
//!
//! Soundness: rule `D` dominates rule `R` only when `D`'s branch-guard chain is a
//! *prefix* of `R`'s — i.e. `D` sits in an enclosing-or-equal region, so whenever `R`
//! renders, `D` does too. This avoids false positives across mutually exclusive
//! branches and is intentionally conservative (strictly-higher priority only, so
//! equal-priority peers are not flagged).

use prompt_ir::{IRKind, PromptDiagnostic, PromptIR};

/// A single enclosing guard on a source line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Guard {
    IfTrue(u32),
    IfElse(u32),
    For(u32),
}

/// The guard chain (enclosing `{% if %}`/`{% for %}` context) for every source line.
fn guard_chains(template: &str) -> Vec<Vec<Guard>> {
    let mut stack: Vec<Guard> = Vec::new();
    let mut per_line: Vec<Vec<Guard>> = Vec::new();

    for line in template.lines() {
        let idx = per_line.len() as u32;
        // A line's guards are the enclosing stack as it stands before this line opens
        // or closes a block.
        per_line.push(stack.clone());

        if let Some(inner) = line
            .trim()
            .strip_prefix("{%")
            .and_then(|s| s.strip_suffix("%}"))
            .map(str::trim)
        {
            if inner.strip_prefix("if ").is_some() {
                stack.push(Guard::IfTrue(idx));
            } else if inner == "else" {
                if let Some(Guard::IfTrue(l)) = stack.last().copied() {
                    *stack.last_mut().unwrap() = Guard::IfElse(l);
                }
            } else if inner == "endif" {
                stack.pop();
            } else if inner.starts_with("for ") {
                stack.push(Guard::For(idx));
            } else if inner == "endfor" {
                stack.pop();
            }
        }
    }
    per_line
}

/// True when `outer` is a prefix of `inner` (outer encloses or equals inner's region).
fn is_prefix(outer: &[Guard], inner: &[Guard]) -> bool {
    outer.len() <= inner.len() && inner[..outer.len()] == *outer
}

/// Detect unreachable (always-shadowed) rules.
pub fn unreachable_rules(ir: &PromptIR, template: &str) -> Vec<PromptDiagnostic> {
    let chains = guard_chains(template);
    let rules: Vec<(&prompt_ir::IRNode, Vec<Guard>)> = ir
        .nodes
        .iter()
        .filter(|n| n.kind == IRKind::Rule)
        .map(|n| {
            let guards = chains
                .get(n.range.start_line as usize)
                .cloned()
                .unwrap_or_default();
            (n, guards)
        })
        .collect();

    let mut diags = Vec::new();
    for (node, guards) in &rules {
        let Some(cat) = &node.meta.category else {
            continue; // uncategorized rules never conflict
        };
        let prio = node.meta.priority.unwrap_or(0);

        if let Some((dom, _)) = rules.iter().find(|(other, og)| {
            other.id != node.id
                && other.meta.category.as_deref() == Some(cat.as_str())
                && other.meta.priority.unwrap_or(0) > prio
                && is_prefix(og, guards)
        }) {
            diags.push(
                PromptDiagnostic::warning(
                    format!(
                        "Rule {} is unreachable: always shadowed by higher-priority rule {} in category '{}'",
                        node.id, dom.id, cat
                    ),
                    node.range,
                )
                .with_code("prompt/unreachable-rule"),
            );
        }
    }
    diags
}

#[cfg(test)]
mod tests {
    use super::*;
    use prompt_template::build_ir;

    #[test]
    fn test_flags_lower_priority_same_region() {
        let t = "// @rule RULE:LOW category=style priority=1\n// @rule RULE:HIGH category=style priority=9\nhi";
        let d = unreachable_rules(&build_ir(t, "f", 1), t);
        assert_eq!(d.len(), 1);
        assert!(d[0].message.contains("RULE:LOW"));
        assert_eq!(d[0].code.as_deref(), Some("prompt/unreachable-rule"));
    }

    #[test]
    fn test_no_flag_across_exclusive_branches() {
        // HIGH is in the if-side, LOW in the else-side: never co-render, not shadowed.
        let t = "{% if x %}\n// @rule RULE:HIGH category=style priority=9\n{% else %}\n// @rule RULE:LOW category=style priority=1\n{% endif %}";
        assert!(unreachable_rules(&build_ir(t, "f", 1), t).is_empty());
    }

    #[test]
    fn test_no_flag_equal_priority_or_uncategorized() {
        let eq = "// @rule RULE:A category=style\n// @rule RULE:B category=style\nhi";
        assert!(unreachable_rules(&build_ir(eq, "f", 1), eq).is_empty());
        let uncat = "// @rule RULE:A priority=1\n// @rule RULE:B priority=9\nhi";
        assert!(unreachable_rules(&build_ir(uncat, "f", 1), uncat).is_empty());
    }

    #[test]
    fn test_flags_nested_rule_dominated_by_outer() {
        // Outer top-level HIGH dominates a nested LOW of the same category.
        let t = "// @rule RULE:HIGH category=style priority=9\n{% if x %}\n// @rule RULE:LOW category=style priority=1\n{% endif %}";
        let d = unreachable_rules(&build_ir(t, "f", 1), t);
        assert_eq!(d.len(), 1);
        assert!(d[0].message.contains("RULE:LOW"));
    }
}
