//! `skillsdbg setup`: make skillsdbg usable by coding agents without them
//! being told about it. Installs skillsdbg's own skill where Claude Code
//! (`.claude/skills`) and Codex and other agents (`.agents/skills`) look,
//! and prints how to register the MCP server.

use anstream::println;
use anyhow::{Context, Result};
use std::path::PathBuf;

use crate::ui::{self, BOLD, DIM, GREEN, RESET, YELLOW};

/// The skill that teaches agents to use skillsdbg (same as skill/skillsdbg/SKILL.md).
pub const SKILL: &str = include_str!("../../skill/SKILL.md");

pub fn run(personal: bool, dry_run: bool) -> Result<bool> {
    let base = if personal {
        crate::discover::home_dir().context("couldn't find your home directory")?
    } else {
        std::env::current_dir()?
    };
    let home = crate::discover::home_dir();
    let cwd = std::env::current_dir()?;
    for dir in [".claude/skills", ".agents/skills"] {
        let file: PathBuf = base.join(dir).join("skillsdbg/SKILL.md");
        let shown = crate::discover::display_path(&file, &cwd, home.as_deref());
        let current = std::fs::read_to_string(&file).ok();
        let action = match &current {
            Some(text) if text == SKILL => "up to date",
            Some(_) => "updated",
            None => "installed",
        };
        if !dry_run && action != "up to date" {
            std::fs::create_dir_all(file.parent().expect("has a parent"))
                .with_context(|| format!("couldn't create {}", file.display()))?;
            std::fs::write(&file, SKILL)
                .with_context(|| format!("couldn't write {}", file.display()))?;
        }
        let verb = if dry_run && action != "up to date" {
            format!("would be {action}")
        } else {
            action.to_string()
        };
        println!("{GREEN}✓{RESET} {BOLD}{shown}{RESET} {DIM}{verb}{RESET}");
    }
    println!(
        "  {DIM}{}{RESET}",
        ui::wrap(
            "Claude Code reads .claude/skills; Codex and other Agent Skills agents read .agents/skills. Agents now use skillsdbg when you ask them to check, preview or fix a skill.",
            2,
            2
        )
    );

    // How the MCP server would be started: this binary, or npx.
    let exe = std::env::current_exe().ok();
    let via_npx = exe.as_ref().is_some_and(|p| {
        p.to_string_lossy().contains("node_modules") || p.to_string_lossy().contains("_npx")
    });
    let cmd = if via_npx {
        "npx -y @agentskillspro/skillsdbg mcp"
    } else {
        "skillsdbg mcp"
    };
    println!("\n{BOLD}Optional: give agents skillsdbg as tools (MCP){RESET}");
    println!("  claude mcp add skillsdbg -- {cmd}");
    println!("  codex mcp add skillsdbg -- {cmd}");
    if dry_run {
        println!("\n{YELLOW}Dry run: nothing was written.{RESET}");
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_skill_matches_the_repo_copy() {
        let repo =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skill/skillsdbg/SKILL.md");
        if let Ok(text) = std::fs::read_to_string(repo) {
            assert_eq!(
                text,
                super::SKILL,
                "skill/skillsdbg/SKILL.md and crates/skillsdbg/skill/SKILL.md differ"
            );
        }
        let parsed = skillsdbg_core::parse(super::SKILL);
        assert!(skillsdbg_core::check(&parsed, None)
            .iter()
            .all(|d| d.severity != skillsdbg_core::Severity::Error));
    }
}
