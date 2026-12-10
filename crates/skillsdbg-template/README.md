# skillsdbg_template

[![crates.io](https://img.shields.io/crates/v/skillsdbg_template.svg?logo=rust)](https://crates.io/crates/skillsdbg_template)
[![docs.rs](https://img.shields.io/docsrs/skillsdbg_template?logo=docs.rs)](https://docs.rs/skillsdbg_template)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE)

> Rust-style templating with branch/variable tracing — the engine behind skillsdbg's `.prompt.rtpl` files and Claude `SKILL.md` substitutions.

`skillsdbg_template` is the templating layer of the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. Unlike a typical text templater, it produces a `RenderResult` that records *every* branch taken, variable accessed, and loop iteration so debuggers and analyzers can reason about what happened.

## What this crate provides

- **`render(content, &ctx)`** — evaluates a `.prompt.rtpl` string against a `serde_json::Value` context and returns rendered text plus rich trace data.
- **`{{ variable }}` interpolation** with dotted-path lookups (`user.profile.name`).
- **`{% if condition %} … {% else %} … {% endif %}`** with `==`, `!=`, `not`, `!`, and truthy checks on bool / string / array / object / null.
- **`{% for item in collection %} … {% endfor %}`** with loop iteration tracking.
- **Annotation parsing** — `parse_annotations(content)` extracts `// @rule`, `// @condition`, `// @breakpoint`, and `// @provider` directives with their attributes and source ranges.
- **`skill` module** — Claude-style `SKILL.md` frontmatter parsing, substitution extraction (`$ARGUMENTS`, `${CLAUDE_SESSION_ID}`), `!command` execution detection, validation.
- **`skill_directory` module** — loads `references/`, `scripts/`, `resources/` subdirectories and validates cross-references.

The `RenderResult` shape:

```rust
pub struct RenderResult {
    pub output: String,                // rendered text
    pub branches_taken: Vec<Branch>,   // every if/else decision
    pub variable_accesses: Vec<VarAccess>,
    pub loop_iterations: Vec<LoopIter>,
}
```

## Install

```toml
[dependencies]
skillsdbg_template = "0.1"
```

## Example

Render a template and inspect which branches the engine took:

```rust
use skillsdbg_template::render;
use serde_json::json;

fn main() {
    let template = r#"
Hello, {{ user.name }}!
{% if user.role == "admin" %}
You have admin access.
{% else %}
Welcome aboard.
{% endif %}
"#;

    let ctx = json!({ "user": { "name": "Alice", "role": "admin" } });
    let result = render(template, &ctx).unwrap();

    println!("{}", result.output);
    // Hello, Alice!
    // You have admin access.

    assert_eq!(result.branches_taken.len(), 1);
    assert!(result.branches_taken[0].taken);
    assert_eq!(result.variable_accesses.len(), 2);
}
```

Parse annotations out of the source:

```rust
use skillsdbg_template::parse_annotations;

let src = "// @rule RULE:GREETING category=style\nHello world";
let annotations = parse_annotations(src);
assert_eq!(annotations[0].id, "RULE:GREETING");
assert_eq!(annotations[0].attributes.get("category").unwrap(), "style");
```

Parse a Claude `SKILL.md`:

```rust
use skillsdbg_template::skill::parse_skill;

let parsed = parse_skill(skill_md_content).unwrap();
println!("Skill: {}", parsed.frontmatter.name);
for substitution in &parsed.arguments_locations {
    println!("$ARGUMENTS at line {}", substitution.range.start_line);
}
```

## Key types

| Type | Purpose |
|---|---|
| `RenderResult` | Output + branches + variable accesses + loop iterations. |
| `TemplateError` | Typed parse / render errors with line+column information. |
| `Annotation` / `AnnotationKind` | Output of `parse_annotations`. |
| `skill::ParsedSkill` | Parsed `SKILL.md` with frontmatter, substitutions, commands. |
| `skill::DocumentKind` | Skill / Template / PlainPrompt detection. |
| `skill_directory::SkillDirectory` | Whole-directory validation. |

## See also

- **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** — the full workspace and CLI.
- [`skillsdbg_ir`](https://crates.io/crates/skillsdbg_ir) — the IR these annotations feed into.
- [`skillsdbg_runtime`](https://crates.io/crates/skillsdbg_runtime) — orchestrates template rendering with LLM calls and DAP breakpoints.
- [Template Syntax guide](https://skillsdbg.agentskillspro.com/guide/templates/) — variables, conditionals, loops, annotations.

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
