//! `skillsdbg new`: a skill that loads, triggers and passes `check` from the
//! first minute.

use anstream::println;
use anyhow::{bail, Context, Result};
use std::path::PathBuf;

use skillsdbg_core::{check::suggest_name, spec};

use crate::ui::{self, BOLD, DIM, GREEN, RESET};

const TEMPLATE: &str = r#"---
name: {name}
description: {description}
argument-hint: [what to work on]
---

# {title}

Work on: $ARGUMENTS

## Steps

1. Read the relevant files before changing anything.
2. Make the change.
3. Check the result and report what you did.

<!--
Useful extras (copy out of the fence what you need, delete the rest):

```markdown
Pull live context in before the model reads the skill (runs in the user's project):
Branch: !`git branch --show-current 2>/dev/null || echo "(not a git repo)"`

Keep long material out of SKILL.md; the agent reads it only when needed:
Follow the [style guide](references/style.md).
```

See what the agent receives:  skillsdbg show {name} "some input"
-->
"#;

pub fn run(
    name: &str,
    personal: bool,
    description: Option<String>,
    dir: Option<PathBuf>,
) -> Result<bool> {
    let slug = suggest_name(name);
    if slug.is_empty() {
        bail!("`{name}` has no letters or digits to make a skill name from");
    }
    if !spec::valid_name(&slug) {
        bail!("`{slug}` isn't a valid skill name (lowercase letters, digits, hyphens; max 64)");
    }
    let root = match (dir, personal) {
        (Some(d), _) => d,
        (None, true) => crate::discover::home_dir()
            .context("couldn't find your home directory")?
            .join(".claude/skills"),
        (None, false) => PathBuf::from(".claude/skills"),
    };
    let folder = root.join(&slug);
    let file = folder.join("SKILL.md");
    if file.exists() {
        bail!("{} already exists", file.display());
    }
    let description = description.unwrap_or_else(|| {
        format!(
            "{}. Use when the user asks to {}.",
            title(&slug),
            slug.replace('-', " ")
        )
    });
    let description = description.trim().to_string();
    if description.is_empty() || description.contains('\n') {
        bail!("the description must be one non-empty line");
    }
    if description.chars().count() > spec::DESCRIPTION_MAX {
        bail!(
            "the description is over {} characters",
            spec::DESCRIPTION_MAX
        );
    }
    let text = TEMPLATE
        .replace("{name}", &slug)
        .replace("{title}", &title(&slug))
        .replace("{description}", &yaml_string(&description));
    // Refuse to write a skill that wouldn't parse back to the same values.
    let parsed = skillsdbg_core::parse(&text);
    if parsed.frontmatter.description().as_deref() != Some(description.as_str()) {
        bail!("couldn't write that description as YAML: {description:?}");
    }
    std::fs::create_dir_all(&folder)
        .with_context(|| format!("couldn't create {}", folder.display()))?;
    std::fs::write(&file, text).with_context(|| format!("couldn't write {}", file.display()))?;

    let shown = crate::discover::display_path(
        &file,
        &std::env::current_dir().unwrap_or_default(),
        crate::discover::home_dir().as_deref(),
    );
    println!("{GREEN}✓{RESET} Created {BOLD}{shown}{RESET}");
    if slug != name {
        println!("  {DIM}(named `{slug}`: skill names are lowercase with hyphens){RESET}");
    }
    println!("  {DIM}Edit the description first: it's the only thing the agent reads to decide when to use it.{RESET}");
    ui::next(&[
        (
            "See what the agent receives:".into(),
            format!("skillsdbg show {slug} \"fix the login bug\""),
        ),
        (
            "Check it as you edit:".into(),
            format!("skillsdbg check {slug}"),
        ),
        (
            "Get squiggles in VS Code:".into(),
            "code --install-extension agentskillspro.skillsdbg".into(),
        ),
    ]);
    Ok(true)
}

fn title(slug: &str) -> String {
    slug.split('-')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The description as a YAML scalar that reads back as the same text
/// (`null`, `yes`, `1.0`, `: ` and friends get quoted).
fn yaml_string(s: &str) -> String {
    let plain = serde_yaml::from_str::<serde_yaml::Value>(&format!("k: {s}"))
        .ok()
        .and_then(|v| v.get("k").and_then(|k| k.as_str().map(String::from)))
        .is_some_and(|v| v == s);
    if plain {
        s.to_string()
    } else {
        serde_json::to_string(s).expect("strings serialize")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions_round_trip() {
        for d in [
            "null",
            "yes",
            "1.0",
            "Fix: it",
            "- dash",
            "'quoted'",
            "a #comment",
            "plain words",
        ] {
            let y = yaml_string(d);
            let v: serde_yaml::Value = serde_yaml::from_str(&format!("k: {y}")).unwrap();
            assert_eq!(v["k"].as_str(), Some(d), "{d} → {y}");
        }
    }

    #[test]
    fn template_is_clean() {
        let text = TEMPLATE
            .replace("{name}", "fix-bug")
            .replace("{title}", "Fix Bug")
            .replace(
                "{description}",
                &yaml_string("Fix a bug: any bug. Use when asked."),
            );
        let skill = skillsdbg_core::parse(&text);
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("fix-bug");
        std::fs::create_dir_all(&dir).unwrap();
        let d = skillsdbg_core::check(&skill, Some(&dir));
        assert!(d.is_empty(), "{d:#?}");
        assert!(skill.commands.is_empty() && skill.links.is_empty());
        assert_eq!(
            skill.frontmatter.description().unwrap(),
            "Fix a bug: any bug. Use when asked."
        );
    }
}
