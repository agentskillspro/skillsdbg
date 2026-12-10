//! Applying the fixes `check` finds, one at a time.
//!
//! Each round re-parses the file, re-checks it and applies the first
//! eligible fix, so edits never overlap and every fix is computed against
//! the current text. By default only [`SAFE_FIXES`] (pure repairs) apply.
//! A bundled script the skill runs directly is also made executable, so an
//! agent allowed to run skillsdbg doesn't need permission for `chmod`.

use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::HashSet;
use std::path::Path;

use skillsdbg_core::check::{self, SAFE_FIXES};

/// A fix that was applied.
#[derive(Debug, Clone, Serialize)]
pub struct Applied {
    pub code: String,
    pub title: String,
    /// 1-based line, before the fix.
    pub line: u32,
}

/// Apply fixes to `file` (a SKILL.md in `dir`). With `all`, apply every fix
/// core offers, including ones that change behaviour or permissions.
pub fn apply(file: &Path, dir: &Path, all: bool) -> Result<Vec<Applied>> {
    let mut applied = Vec::new();
    let mut tried: HashSet<(String, String)> = HashSet::new();
    for _ in 0..64 {
        let text = std::fs::read_to_string(file)
            .with_context(|| format!("couldn't read {}", file.display()))?;
        let skill = skillsdbg_core::parse(&text);
        let found = check::check(&skill, Some(dir));
        let next = found.iter().find_map(|d| {
            let fix = d.fix.as_ref()?;
            let eligible = all || SAFE_FIXES.contains(&d.code);
            let key = (d.code.to_string(), fix.title.clone());
            (eligible && !tried.contains(&key)).then_some((d, fix, key))
        });
        let Some((d, fix, key)) = next else { break };
        tried.insert(key);
        let fixed = check::apply(&text, fix);
        if fixed == text {
            continue;
        }
        // Never write something that no longer parses as a skill.
        let reparsed = skillsdbg_core::parse(&fixed);
        if reparsed.frontmatter.state != skillsdbg_core::parse::FrontmatterState::Ok
            && skill.frontmatter.state == skillsdbg_core::parse::FrontmatterState::Ok
        {
            continue;
        }
        std::fs::write(file, &fixed)
            .with_context(|| format!("couldn't write {}", file.display()))?;
        applied.push(Applied {
            code: d.code.to_string(),
            title: fix.title.clone(),
            line: d.span.line + 1,
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let text = std::fs::read_to_string(file)?;
        let found = check::check(&skillsdbg_core::parse(&text), Some(dir));
        for d in found.iter().filter(|d| d.code == "script-not-executable") {
            let Some(rel) = &d.file else { continue };
            let script = dir.join(rel);
            let mut perms = std::fs::metadata(&script)?.permissions();
            // Execute wherever read is allowed: u+x, and g+x/o+x likewise.
            perms.set_mode(perms.mode() | ((perms.mode() & 0o444) >> 2));
            std::fs::set_permissions(&script, perms)
                .with_context(|| format!("couldn't make {} executable", script.display()))?;
            applied.push(Applied {
                code: d.code.to_string(),
                title: format!("Make `{rel}` executable"),
                line: d.span.line + 1,
            });
        }
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_safe_fixes_only_by_default() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        std::fs::create_dir_all(dir.join("references")).unwrap();
        std::fs::write(dir.join("references/style.md"), "x\n").unwrap();
        let file = dir.join("SKILL.md");
        std::fs::write(
            &file,
            "---\nname: a\ndescription: d\npaths: [src] [tests]\n---\nSee [s](references/styel.md). Costs $5.\n",
        )
        .unwrap();
        let done = apply(&file, &dir, false).unwrap();
        let codes: Vec<_> = done.iter().map(|a| a.code.as_str()).collect();
        assert_eq!(codes, vec!["unquoted-brackets", "broken-link"]);
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("paths: \"[src] [tests]\""));
        assert!(text.contains("(references/style.md)"));
        assert!(
            text.contains("Costs $5."),
            "dollar-number is a judgement call"
        );
        let more = apply(&file, &dir, true).unwrap();
        assert_eq!(
            more.iter().map(|a| a.code.as_str()).collect::<Vec<_>>(),
            vec!["dollar-number"]
        );
        assert!(
            apply(&file, &dir, true).unwrap().is_empty(),
            "nothing left, no loop"
        );
    }

    #[cfg(unix)]
    #[test]
    fn makes_scripts_the_skill_runs_executable() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a");
        std::fs::create_dir_all(dir.join("scripts")).unwrap();
        let script = dir.join("scripts/go.sh");
        std::fs::write(&script, "#!/bin/sh\necho\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o644)).unwrap();
        let file = dir.join("SKILL.md");
        std::fs::write(
            &file,
            "---\nname: a\ndescription: d\n---\nRun ${CLAUDE_SKILL_DIR}/scripts/go.sh\n",
        )
        .unwrap();
        let done = apply(&file, &dir, false).unwrap();
        assert_eq!(done[0].code, "script-not-executable");
        let mode = std::fs::metadata(&script).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
        assert!(apply(&file, &dir, false).unwrap().is_empty());
    }
}
