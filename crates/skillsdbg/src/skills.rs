//! Turning what the user typed (`deploy`, `./skills/deploy`, a SKILL.md
//! path, or nothing) into a loaded skill, and rendering it.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::time::Duration;

use skillsdbg_core::permission::Rules;
use skillsdbg_core::render::{Exec, Hooks, Invocation, Rendered};
use skillsdbg_core::trace::{self, SkillInfo, Trace};
use skillsdbg_core::{check, parse, Diagnostic, Skill};

use crate::discover::{self, Found, Source};

/// How to run a skill's commands.
#[derive(Debug, Clone, Copy)]
pub struct RunOptions {
    pub exec: bool,
    pub timeout: Duration,
    /// Simulate auto mode: commands not allowed by a rule don't abort.
    pub auto_mode: bool,
}

/// A skill loaded from disk.
pub struct Loaded {
    /// The SKILL.md file.
    pub file: PathBuf,
    /// Its folder, absolute.
    pub dir: PathBuf,
    pub skill: Skill,
    pub source: Source,
    /// The name the agent knows it by (frontmatter, else folder).
    pub name: String,
    /// Path as shown to the user.
    pub display: String,
}

impl Loaded {
    pub fn read(file: PathBuf, source: Source) -> Result<Self> {
        let meta = std::fs::metadata(&file)
            .with_context(|| format!("couldn't read {}", file.display()))?;
        anyhow::ensure!(meta.is_file(), "{} isn't a regular file", file.display());
        anyhow::ensure!(
            meta.len() <= 4_000_000,
            "{} is over 4 MB; not a skill",
            file.display()
        );
        let bytes =
            std::fs::read(&file).with_context(|| format!("couldn't read {}", file.display()))?;
        let text = String::from_utf8(bytes)
            .with_context(|| format!("{} isn't UTF-8 text", file.display()))?;
        let skill = parse(&text);
        let dir = file
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = dir.canonicalize().unwrap_or(dir);
        let folder = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("skill")
            .to_string();
        let name = skill.frontmatter.name().unwrap_or(folder);
        let cwd = std::env::current_dir().unwrap_or_default();
        let display = discover::display_path(&file, &cwd, discover::home_dir().as_deref());
        Ok(Self {
            file,
            dir,
            skill,
            source,
            name,
            display,
        })
    }

    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        check(&self.skill, Some(&self.dir))
    }

    pub fn info(&self) -> SkillInfo {
        SkillInfo {
            name: self.name.clone(),
            description: self.skill.frontmatter.description().unwrap_or_default(),
            path: self.display.clone(),
            source: self.source.label().into(),
        }
    }

    fn invocation(&self, args: &str, opts: RunOptions, session_id: &str) -> Invocation {
        let project = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let rules = Rules::load(&project, discover::home_dir().as_deref());
        Invocation {
            args: args.to_string(),
            session_id: session_id.to_string(),
            skill_dir: self.dir.clone(),
            project_dir: project,
            effort: self.skill.frontmatter.str("effort"),
            exec: if opts.exec {
                Exec::Run {
                    timeout: opts.timeout,
                }
            } else {
                Exec::DryRun
            },
            rules,
            auto_mode: opts.auto_mode,
            cancel: None,
        }
    }

    /// Render for `args`, calling `hooks` around each command.
    pub fn render(&self, args: &str, opts: RunOptions, hooks: &mut dyn Hooks) -> Rendered {
        let session = session_id();
        let inv = self.invocation(args, opts, &session);
        skillsdbg_core::render::render_with(&self.skill, &inv, hooks)
    }

    /// Render, keeping what a trace needs: the session id and the context.
    pub fn render_full(&self, args: &str, opts: RunOptions, hooks: &mut dyn Hooks) -> Rendering {
        let session = session_id();
        let inv = self.invocation(args, opts, &session);
        let rendered = skillsdbg_core::render::render_with(&self.skill, &inv, hooks);
        let home = discover::home_dir();
        let context = trace::Context {
            cwd: discover::display_path(&inv.project_dir, Path::new("\0"), home.as_deref()),
            shell: rendered.shell,
            timeout_secs: opts.timeout.as_secs(),
            auto_mode: opts.auto_mode,
            platform: std::env::consts::OS,
            permission_sources: inv
                .rules
                .sources
                .iter()
                .map(|s| discover::display_path(Path::new(s), Path::new("\0"), home.as_deref()))
                .collect(),
            source_sha256: trace::sha256(self.skill.source.as_bytes()),
        };
        Rendering {
            rendered,
            session,
            context,
            args: args.to_string(),
            exec: opts.exec,
        }
    }

    /// Render and wrap in a `skillsdbg.trace/v1` document.
    pub fn trace(&self, args: &str, opts: RunOptions, hooks: &mut dyn Hooks) -> Trace {
        self.to_trace(self.render_full(args, opts, hooks))
    }

    pub fn to_trace(&self, r: Rendering) -> Trace {
        Trace::new(
            format!("skillsdbg {}", env!("CARGO_PKG_VERSION")),
            self.info(),
            &r.args,
            &r.session,
            r.exec,
            r.rendered,
            self.diagnostics(),
            r.context,
        )
    }
}

/// A rendered run with what a trace needs.
pub struct Rendering {
    pub rendered: Rendered,
    pub session: String,
    pub context: trace::Context,
    pub args: String,
    pub exec: bool,
}

/// A fresh session id, like the agent would assign.
pub fn session_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mixed = nanos ^ ((std::process::id() as u128) << 64);
    format!("skillsdbg-{:016x}", (mixed as u64) ^ ((mixed >> 64) as u64))
}

/// Every skill relevant from here, and directories that couldn't be read.
pub fn installed() -> (Vec<Found>, Vec<String>) {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    discover::installed(&cwd, discover::home_dir().as_deref())
}

/// Resolve `target` (a path, a skill name, or nothing) to one skill.
pub fn resolve(target: Option<&str>) -> Result<Loaded> {
    match target {
        Some(t) => {
            let path = Path::new(t);
            if path.exists() {
                let file = discover::skill_file(path.to_path_buf())?;
                return Loaded::read(file, Source::Other);
            }
            by_name(t)
        }
        None => {
            if Path::new("SKILL.md").is_file() {
                return Loaded::read(PathBuf::from("SKILL.md"), Source::Other);
            }
            let (all, _) = installed();
            let loaded: Vec<Found> = all
                .into_iter()
                .filter(|f| f.source != Source::Other)
                .collect();
            match loaded.as_slice() {
                [only] => Loaded::read(only.path.clone(), only.source),
                [] => bail!("no skills found here or in ~/.claude/skills; create one with `skillsdbg new my-skill`"),
                _ => {
                    let names = names(&loaded);
                    bail!(
                        "which skill? Pass a name or path, e.g. `skillsdbg show {}`\n  skills here: {}",
                        names.first().cloned().unwrap_or_default(),
                        names.join(", ")
                    )
                }
            }
        }
    }
}

fn names(found: &[Found]) -> Vec<String> {
    found
        .iter()
        .filter_map(|f| Loaded::read(f.path.clone(), f.source).ok())
        .map(|l| l.name)
        .collect()
}

/// The name you'd type after `/` to run a loaded skill: plugin skills are
/// `plugin:name`.
pub fn invoked_as(l: &Loaded) -> String {
    match l.source {
        Source::Plugin => {
            let plugin = l
                .dir
                .parent()
                .and_then(Path::parent)
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("plugin");
            format!("{plugin}:{}", l.name)
        }
        _ => l.name.clone(),
    }
}

/// Find a skill by the name you'd type after `/`, picking the one the agent
/// would run: personal over project over nested.
fn by_name(name: &str) -> Result<Loaded> {
    let (all, _) = installed();
    let mut loaded: Vec<Loaded> = all
        .iter()
        .filter(|f| f.source != Source::Other)
        .filter_map(|f| Loaded::read(f.path.clone(), f.source).ok())
        .collect();
    loaded.sort_by_key(|l| l.source);
    let wanted = name.trim_start_matches('/');
    if let Some(i) = loaded.iter().position(|l| invoked_as(l) == wanted) {
        return Ok(loaded.swap_remove(i));
    }
    // Skills the agent doesn't load can still be named by folder.
    if let Some(f) = all.iter().find(|f| {
        f.path
            .parent()
            .and_then(|p| p.file_name())
            .is_some_and(|n| n == wanted)
    }) {
        return Loaded::read(f.path.clone(), f.source);
    }
    let candidates: Vec<String> = loaded.iter().map(invoked_as).collect();
    match skillsdbg_core::check::nearest(wanted, &candidates) {
        Some(near) => bail!("no skill named `{wanted}`. Did you mean `{near}`?"),
        None if candidates.is_empty() => {
            bail!("no skill or path `{wanted}`, and no skills found here or in ~/.claude/skills")
        }
        None => bail!(
            "no skill or path `{wanted}`. Skills here: {}",
            candidates.join(", ")
        ),
    }
}

/// Join CLI words into the argument string the user would type after
/// `/name`, so the agent splits it back into the same words.
pub fn join_args(words: &[String]) -> String {
    skillsdbg_core::parse::join_args(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_round_trip_through_the_agent_split() {
        let words = vec![
            "42".to_string(),
            "two words".into(),
            "O'Reilly".into(),
            "x".into(),
        ];
        let joined = join_args(&words);
        assert_eq!(skillsdbg_core::parse::split_args(&joined), words);
    }

    #[test]
    fn session_ids_look_right() {
        let s = session_id();
        assert!(s.starts_with("skillsdbg-"));
        assert_eq!(s.len(), "skillsdbg-".len() + 16);
    }
}
