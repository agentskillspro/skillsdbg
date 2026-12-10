//! `skillsdbg` with no arguments: every skill relevant here, where the
//! agent loads it from, what it costs in context, and the one thing to fix
//! first.

use anstream::println;
use anyhow::Result;
use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;

use skillsdbg_core::Severity;

use crate::discover::{self, Source};
use crate::skills::{self, Loaded, RunOptions};
use crate::ui::{self, BOLD, DIM, GREEN, RED, RESET, YELLOW};

#[derive(Serialize)]
pub struct Row {
    /// What you'd type after `/` (plugin skills are `plugin:name`).
    name: String,
    path: String,
    source: &'static str,
    /// Tokens of the listing line, in every conversation (0 if hidden, not
    /// loaded at startup, or shadowed).
    listed: usize,
    hidden: bool,
    /// Tokens the model reads when the skill runs (no arguments, dry run;
    /// command output not included).
    loaded: usize,
    files: usize,
    commands: usize,
    errors: usize,
    warnings: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    shadowed_by: Option<String>,
    top: Option<String>,
    top_code: Option<&'static str>,
    top_line: Option<u32>,
    #[serde(skip)]
    order: Source,
}

/// Every skill relevant here (or under `path`), sorted worst first, and the
/// paths that couldn't be read.
pub fn rows(path: Option<&std::path::Path>) -> Result<(Vec<Row>, Vec<String>)> {
    let cwd = std::env::current_dir()?;
    let (found, walk_errors) = match path {
        Some(p) => {
            let (files, errors) = discover::skill_files(p)?;
            let found: Vec<discover::Found> = files
                .into_iter()
                .map(|path| discover::Found {
                    path,
                    source: Source::Other,
                })
                .collect();
            (found, errors)
        }
        None => skills::installed(),
    };
    let mut rows = Vec::new();
    for f in &found {
        match Loaded::read(f.path.clone(), f.source) {
            Ok(l) => rows.push(row(&l)),
            Err(e) => rows.push(unreadable(&f.path, f.source, &cwd, &e)),
        }
    }
    shadowing(&mut rows);
    rows.sort_by(|a, b| {
        (
            b.errors > 0,
            b.warnings > 0,
            std::cmp::Reverse(b.order),
            b.loaded,
        )
            .cmp(&(
                a.errors > 0,
                a.warnings > 0,
                std::cmp::Reverse(a.order),
                a.loaded,
            ))
    });
    Ok((rows, walk_errors))
}

pub fn run(path: Option<PathBuf>, json: bool, all: bool) -> Result<bool> {
    let cwd = std::env::current_dir()?;
    let home = discover::home_dir();
    let (rows, walk_errors) = rows(path.as_deref())?;

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &serde_json::json!({ "skills": rows, "unreadable": walk_errors })
            )?
        );
        return Ok(rows.iter().all(|r| r.errors == 0) && walk_errors.is_empty());
    }

    if rows.is_empty() {
        println!("{BOLD}skillsdbg{RESET} found no skills. It looked in:");
        let places = match &path {
            Some(p) => vec![p.clone()],
            None => discover::searched_locations(&cwd, home.as_deref()),
        };
        for p in places {
            println!(
                "  {DIM}{}{RESET}",
                discover::display_path(&p, &cwd, home.as_deref())
            );
        }
        ui::next(&[(
            "Create your first skill:".into(),
            "skillsdbg new my-skill".into(),
        )]);
        return Ok(true);
    }

    let always: usize = rows.iter().map(|r| r.listed).sum();
    println!(
        "{BOLD}skillsdbg{RESET} · {} · {BOLD}~{} tokens{RESET} of skill listings at the start of each session\n",
        ui::plural(rows.len(), "skill", "skills"),
        ui::tokens(always)
    );

    // Healthy personal skills are noise when you're working on a project.
    let has_project = rows
        .iter()
        .any(|r| r.order != Source::Personal && !r.path.starts_with("~/"));
    // Your own skills in your home folder (~/.claude/skills, ~/.agents/skills).
    let in_home = |r: &Row| r.order == Source::Personal || r.path.starts_with("~/");
    let (shown, folded): (Vec<&Row>, Vec<&Row>) = rows
        .iter()
        .partition(|r| all || !has_project || !in_home(r) || r.errors > 0 || r.warnings > 0);

    let name_w = shown
        .iter()
        .map(|r| r.name.chars().count())
        .max()
        .unwrap_or(5)
        .clamp(5, 28);
    let issue_w = ui::columns().saturating_sub(name_w + 41).max(30);
    println!(
        "  {DIM}{}  {}  {}  {}  {}  STATUS{RESET}",
        ui::pad("SKILL", name_w),
        ui::pad("WHERE", 8),
        ui::rpad("LISTED", 6),
        ui::rpad("ON RUN", 6),
        ui::rpad("FILES", 5),
    );
    for r in &shown {
        let at = r
            .top_line
            .map(|l| format!(" {DIM}line {l}{RESET}"))
            .unwrap_or_default();
        let clip = |t: &str| ui::clip(t, issue_w.saturating_sub(9));
        let status = match (&r.top, r.errors, r.warnings) {
            (Some(t), e, _) if e > 0 => format!("{RED}✗ {}{RESET}{at}", clip(t)),
            (Some(t), _, w) if w > 0 => format!("{YELLOW}! {}{RESET}{at}", clip(t)),
            _ => format!("{GREEN}✓{RESET}"),
        };
        let listed = match r.order {
            _ if r.shadowed_by.is_some() => format!("{DIM}–{RESET}"),
            _ if r.hidden => format!("{DIM}hidden{RESET}"),
            Source::Personal | Source::Project => ui::tokens(r.listed),
            Source::Nested => format!("{DIM}later{RESET}"),
            Source::Agents => format!("{DIM}–{RESET}"),
            Source::Plugin => format!("{DIM}plugin{RESET}"),
            Source::Other => format!("{DIM}–{RESET}"),
        };
        println!(
            "  {}  {}  {}  {}  {}  {}",
            ui::pad(&ui::clip(&r.name, name_w), name_w),
            ui::pad(&format!("{DIM}{}{RESET}", r.source), 8),
            ui::rpad(&listed, 6),
            ui::rpad(&ui::tokens(r.loaded), 6),
            ui::rpad(&r.files.to_string(), 5),
            status
        );
    }
    if !folded.is_empty() {
        println!(
            "  {DIM}+ {} in your home folder with no problems (~{} listed tokens) · skillsdbg --all{RESET}",
            ui::plural(folded.len(), "skill", "skills"),
            ui::tokens(folded.iter().map(|r| r.listed).sum())
        );
    }

    let failing = rows.iter().filter(|r| r.errors > 0).count();
    let warned = rows
        .iter()
        .filter(|r| r.errors == 0 && r.warnings > 0)
        .count();
    let ok = rows.len() - failing - warned;
    println!(
        "\n  {}{}{RESET} · {}{}{RESET} · {}{}{RESET}",
        if failing > 0 { RED } else { DIM },
        ui::plural(failing, "skill broken", "skills broken"),
        if warned > 0 { YELLOW } else { DIM },
        ui::plural(warned, "with warnings", "with warnings"),
        GREEN,
        ui::plural(ok, "ok", "ok"),
    );
    let legend = format!("{DIM}LISTED: listing tokens at startup · ON RUN: tokens when the skill runs, before command output (estimates; Claude Code may trim listings to its budget){RESET}");
    println!("  {}", ui::wrap(&legend, 2, 2));
    if rows.iter().any(|r| r.order == Source::Agents) {
        println!("  {DIM}agents: in .agents/skills, loaded by Codex and other Agent Skills agents, not Claude Code{RESET}");
    }
    if rows.iter().any(|r| r.order == Source::Other) {
        println!("  {DIM}unloaded: not in a .claude/skills folder, so Claude Code doesn't load it{RESET}");
    }
    if !walk_errors.is_empty() {
        println!(
            "  {YELLOW}{} couldn't be read{RESET} {DIM}({}){RESET}",
            ui::plural(walk_errors.len(), "path", "paths"),
            ui::clip(&walk_errors[0], 60)
        );
    }

    // Next steps: fix the worst, look inside the biggest, keep it fixed.
    let mut next = Vec::new();
    if let Some(r) = rows.iter().find(|r| r.errors > 0 || r.warnings > 0) {
        next.push((
            format!("See every problem in {}:", r.name),
            format!("skillsdbg check {}", arg(r)),
        ));
    }
    if let Some(r) = rows
        .iter()
        .filter(|r| r.order != Source::Other && r.top_code != Some("unreadable"))
        .max_by_key(|r| (r.commands > 0, r.loaded))
    {
        next.push((
            format!("See exactly what the agent gets from {}:", r.name),
            format!("skillsdbg show {}", arg(r)),
        ));
    }
    if failing > 0 {
        next.push((
            "Stop broken skills reaching main:".into(),
            "skillsdbg check --format github".into(),
        ));
    } else if let Some(r) = rows.first() {
        next.push((
            "Step through one like a debugger:".into(),
            format!("skillsdbg step {}", arg(r)),
        ));
    }
    ui::next(&next);
    Ok(failing == 0)
}

/// How to refer to a skill in a suggested command: by name if it's loaded
/// and that resolves to it, else by path.
fn arg(r: &Row) -> String {
    let by_name = r.order != Source::Other
        && r.shadowed_by.is_none()
        && r.name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ':');
    if by_name {
        r.name.clone()
    } else {
        ui::shell_quote(r.path.trim_end_matches("/SKILL.md"))
    }
}

/// Mark skills another of the same name hides (personal beats project,
/// project beats nested).
fn shadowing(rows: &mut [Row]) {
    let candidates: Vec<(String, Source, String)> = rows
        .iter()
        .filter(|r| matches!(r.order, Source::Personal | Source::Project | Source::Nested))
        .map(|r| (r.name.clone(), r.order, r.path.clone()))
        .collect();
    for r in rows.iter_mut() {
        if !matches!(r.order, Source::Project | Source::Nested) {
            continue;
        }
        if let Some((_, _, path)) = candidates
            .iter()
            .filter(|(n, s, p)| *n == r.name && *s < r.order && *p != r.path)
            .min_by_key(|(_, s, _)| *s)
        {
            r.shadowed_by = Some(path.clone());
            r.listed = 0;
            r.warnings += 1;
            if r.errors == 0 {
                r.top = Some(format!("shadowed: /{} runs {path} instead", r.name));
                r.top_code = Some("shadowed");
                r.top_line = None;
            }
        }
    }
}

fn unreadable(
    path: &std::path::Path,
    source: Source,
    cwd: &std::path::Path,
    e: &anyhow::Error,
) -> Row {
    Row {
        name: path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("?")
            .to_string(),
        path: discover::display_path(path, cwd, discover::home_dir().as_deref()),
        source: source.label(),
        listed: 0,
        hidden: false,
        loaded: 0,
        files: 0,
        commands: 0,
        errors: 1,
        warnings: 0,
        shadowed_by: None,
        top: Some(format!("couldn't read it: {e:#}")),
        top_code: Some("unreadable"),
        top_line: None,
        order: source,
    }
}

fn row(l: &Loaded) -> Row {
    let diags = l.diagnostics();
    let opts = RunOptions {
        exec: false,
        timeout: Duration::from_secs(1),
        auto_mode: false,
    };
    let rendered = l.render("", opts, &mut |_: &str| false);
    let top = diags
        .iter()
        .filter(|d| d.severity != Severity::Info)
        .min_by_key(|d| d.severity);
    Row {
        name: skills::invoked_as(l),
        path: l.display.clone(),
        source: l.source.label(),
        listed: if l.source.at_startup() {
            rendered.listing.tokens
        } else {
            0
        },
        hidden: rendered.listing.hidden,
        loaded: skillsdbg_core::spec::tokens(&rendered.output),
        files: rendered.resources.len(),
        commands: rendered.commands.len(),
        errors: diags
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count(),
        warnings: diags
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .count(),
        shadowed_by: None,
        top: top.map(|d| d.message.replace('`', "")),
        top_code: top.map(|d| d.code),
        top_line: top.map(|d| d.span.line + 1),
        order: l.source,
    }
}
