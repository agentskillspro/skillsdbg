//! Finding SKILL.md files, and telling apart the ones the agent loads.
//!
//! Claude Code loads (<https://code.claude.com/docs/en/skills#where-skills-live>):
//! - personal skills: `~/.claude/skills/<name>/SKILL.md`;
//! - project skills: `.claude/skills/<name>/SKILL.md` in the start directory
//!   and every parent up to the repository root;
//! - nested skills: `<subdir>/.claude/skills/…`, once the agent touches a
//!   file in `<subdir>`;
//! - plugin skills: `<plugin>/skills/<name>/SKILL.md`, as `/plugin:name`.
//!
//! On a name clash personal beats project. Any other SKILL.md in the
//! repository isn't loaded at all; skillsdbg still checks it.

use anyhow::{bail, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Directories never worth descending into.
const SKIP_DIRS: &[&str] = &["node_modules", "target", "dist", "build", "vendor"];

/// Hidden directories that commonly hold skills.
const HIDDEN_SKILL_DIRS: &[&str] = &[".claude", ".agents", ".cursor", ".codex", ".claude-plugin"];

/// Maximum directory depth for a project-wide scan.
const MAX_DEPTH: usize = 8;

/// The user's home directory. `$HOME` wins when set (also on Windows, where
/// Git Bash sets it and `dirs` would otherwise ignore it).
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
        .or_else(dirs::home_dir)
}

/// Where a skill comes from, in the agent's order of precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// `~/.claude/skills`: loaded everywhere; wins name clashes.
    Personal,
    /// `.claude/skills` here or in a parent directory: loaded at startup.
    Project,
    /// `.claude/skills` in a subdirectory: loaded once the agent works there.
    Nested,
    /// `.agents/skills` (here, in a parent, or in your home): loaded by Codex
    /// and other Agent Skills agents, not by Claude Code.
    Agents,
    /// A plugin's `skills/` folder: loaded as `/plugin:name` when enabled.
    Plugin,
    /// Anywhere else: not loaded by Claude Code.
    Other,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Personal => "personal",
            Source::Project => "project",
            Source::Nested => "nested",
            Source::Agents => "agents",
            Source::Plugin => "plugin",
            Source::Other => "unloaded",
        }
    }

    /// In context from the start of every session.
    pub fn at_startup(self) -> bool {
        matches!(self, Source::Personal | Source::Project)
    }
}

#[derive(Debug, Clone)]
pub struct Found {
    pub path: PathBuf,
    pub source: Source,
}

/// Find SKILL.md files under `path` (a file or directory).
///
/// Errors if `path` doesn't exist, so typos aren't reported as "no skills".
/// Also returns the paths that couldn't be read, so a scan that missed
/// something doesn't pass as complete.
pub fn skill_files(path: &Path) -> Result<(Vec<PathBuf>, Vec<String>)> {
    if !path.exists() {
        bail!("path not found: {}", path.display());
    }
    if path.is_file() {
        return Ok((vec![path.to_path_buf()], Vec::new()));
    }
    Ok(walk(path, true))
}

/// Accept either a SKILL.md path or the skill's directory.
pub fn skill_file(path: PathBuf) -> Result<PathBuf> {
    if path.is_dir() {
        let file = path.join("SKILL.md");
        anyhow::ensure!(file.is_file(), "no SKILL.md in {}", path.display());
        return Ok(file);
    }
    Ok(path)
}

/// The repository root above `dir` (the nearest directory with `.git`).
pub fn repo_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

/// Every skill relevant from `cwd`: what the agent loads (with its source)
/// plus every other SKILL.md in the project. Deduplicated; also returns the
/// directories that couldn't be read.
pub fn installed(cwd: &Path, home: Option<&Path>) -> (Vec<Found>, Vec<String>) {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut add = |path: PathBuf, source: Source, out: &mut Vec<Found>| {
        let abs = if path.is_absolute() {
            path.clone()
        } else {
            cwd.join(&path)
        };
        let key = abs.canonicalize().unwrap_or(abs);
        if seen.insert(key) {
            out.push(Found { path, source });
        }
    };

    if let Some(dir) = home
        .map(|h| h.join(".claude/skills"))
        .filter(|d| d.is_dir())
    {
        for p in direct_skills(&dir) {
            add(p, Source::Personal, &mut out);
        }
    }
    // The start directory and its parents, up to the repository root.
    let stop = repo_root(cwd);
    for dir in cwd.ancestors() {
        let skills = dir.join(".claude/skills");
        if skills.is_dir() && Some(dir) != home {
            for p in direct_skills(&skills) {
                add(p, Source::Project, &mut out);
            }
        }
        let agents = dir.join(".agents/skills");
        if agents.is_dir() && Some(dir) != home {
            for p in direct_skills(&agents) {
                add(p, Source::Agents, &mut out);
            }
        }
        if Some(dir) == stop.as_deref() || stop.is_none() {
            break;
        }
    }
    // Everything else below the start directory.
    let (files, errors) = walk(cwd, true);
    for p in files {
        let source = classify(&p, cwd);
        add(p, source, &mut out);
    }
    (out, errors)
}

/// `<dir>/<name>/SKILL.md` for each skill folder directly in `dir`.
fn direct_skills(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join("SKILL.md"))
        .filter(|p| p.is_file())
        .collect();
    v.sort();
    v
}

/// What a SKILL.md found under `cwd` is to the agent.
fn classify(p: &Path, cwd: &Path) -> Source {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    };
    let skill_dir = abs.parent();
    let skills = skill_dir.and_then(Path::parent);
    let owner = skills.and_then(Path::parent);
    match (skills.and_then(Path::file_name), owner) {
        (Some(n), Some(owner))
            if n == "skills" && owner.file_name().is_some_and(|f| f == ".claude") =>
        {
            let base = owner.parent().unwrap_or(owner);
            if base == cwd {
                Source::Project
            } else {
                Source::Nested
            }
        }
        (Some(n), Some(owner))
            if n == "skills" && owner.join(".claude-plugin/plugin.json").is_file() =>
        {
            Source::Plugin
        }
        _ => Source::Other,
    }
}

/// Places [`installed`] looks, for "nothing found" messages.
pub fn searched_locations(cwd: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut v = vec![cwd.join(".claude/skills"), cwd.to_path_buf()];
    if let Some(h) = home {
        v.push(h.join(".claude/skills"));
    }
    v
}

/// SKILL.md files under `root` (honouring .gitignore when asked), and the
/// paths that couldn't be read.
fn walk(root: &Path, respect_gitignore: bool) -> (Vec<PathBuf>, Vec<String>) {
    let mut errors = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in ignore::WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(respect_gitignore)
        .git_global(false)
        .git_exclude(respect_gitignore)
        .require_git(false)
        .max_depth(Some(MAX_DEPTH))
        .follow_links(false)
        .filter_entry(|e| {
            if e.depth() == 0 || !e.file_type().is_some_and(|t| t.is_dir()) {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            if name.starts_with('.') {
                HIDDEN_SKILL_DIRS.contains(&name.as_ref())
            } else {
                !SKIP_DIRS.contains(&name.as_ref())
            }
        })
        .build()
    {
        match entry {
            Ok(e) if e.file_type().is_some_and(|t| t.is_file()) && e.file_name() == "SKILL.md" => {
                let p = e.into_path();
                files.push(match p.strip_prefix(".") {
                    Ok(rel) if !rel.as_os_str().is_empty() => rel.to_path_buf(),
                    _ => p,
                });
            }
            Ok(_) => {}
            Err(e) => errors.push(e.to_string()),
        }
    }
    files.sort();
    (files, errors)
}

/// A path for display: forward slashes on every OS, so commands can be
/// copy-pasted and GitHub annotations resolve.
pub fn slash(path: &Path) -> String {
    let s = path.display().to_string();
    if cfg!(windows) {
        s.replace('\\', "/")
    } else {
        s
    }
}

/// A path relative to `base` when possible, for compact display.
pub fn display_path(path: &Path, base: &Path, home: Option<&Path>) -> String {
    if let Ok(rel) = path.strip_prefix(base) {
        return slash(rel);
    }
    if let Some(rel) = home.and_then(|h| path.strip_prefix(h).ok()) {
        return format!("~/{}", slash(rel));
    }
    slash(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn skill(dir: &Path, rel: &str) {
        let p = dir.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "---\nname: x\ndescription: y\n---\n").unwrap();
    }

    fn sources(found: &[Found], base: &Path) -> Vec<(String, Source)> {
        found
            .iter()
            .map(|f| {
                let abs = if f.path.is_absolute() {
                    f.path.clone()
                } else {
                    base.join(&f.path)
                };
                (slash(abs.strip_prefix(base).unwrap_or(&abs)), f.source)
            })
            .collect()
    }

    #[test]
    fn classifies_like_the_agent() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("repo");
        let home = t.path().join("home");
        fs::create_dir_all(root.join(".git")).unwrap();
        skill(&root, ".claude/skills/rootskill/SKILL.md");
        skill(&root, "app/.claude/skills/here/SKILL.md");
        skill(&root, "app/pkg/.claude/skills/deep/SKILL.md");
        skill(&root, "app/plug/skills/p/SKILL.md");
        fs::write(
            root.join("app/plug/.claude-plugin/plugin.json").tap_dir(),
            "{}",
        )
        .unwrap();
        skill(&root, "app/examples/demo/SKILL.md");
        skill(&home, ".claude/skills/mine/SKILL.md");
        let (found, errors) = installed(&root.join("app"), Some(&home));
        assert!(errors.is_empty());
        let mut got = sources(&found, t.path());
        got.sort();
        assert_eq!(
            got,
            vec![
                ("home/.claude/skills/mine/SKILL.md".into(), Source::Personal),
                (
                    "repo/.claude/skills/rootskill/SKILL.md".into(),
                    Source::Project
                ),
                (
                    "repo/app/.claude/skills/here/SKILL.md".into(),
                    Source::Project
                ),
                ("repo/app/examples/demo/SKILL.md".into(), Source::Other),
                (
                    "repo/app/pkg/.claude/skills/deep/SKILL.md".into(),
                    Source::Nested
                ),
                ("repo/app/plug/skills/p/SKILL.md".into(), Source::Plugin),
            ]
        );
    }

    trait TapDir {
        fn tap_dir(self) -> Self;
    }
    impl TapDir for PathBuf {
        fn tap_dir(self) -> Self {
            fs::create_dir_all(self.parent().unwrap()).unwrap();
            self
        }
    }

    #[test]
    fn missing_path_is_an_error() {
        assert!(skill_files(Path::new("/definitely/not/here")).is_err());
    }

    #[test]
    fn hidden_dirs_other_than_skill_homes_are_skipped() {
        let t = tempfile::tempdir().unwrap();
        skill(t.path(), ".claude/skills/a/SKILL.md");
        skill(t.path(), ".git/x/SKILL.md");
        skill(t.path(), "node_modules/pkg/SKILL.md");
        let (found, _) = skill_files(t.path()).unwrap();
        assert_eq!(found.len(), 1);
    }
}
