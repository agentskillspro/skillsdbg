//! `skillsdbg check`: every problem, compiler-style, with the line and the
//! fix. `--format github` annotates pull requests.

use anstream::println;
use anyhow::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

use skillsdbg_core::{Diagnostic, Severity};

use crate::discover::{self, Source};
use crate::fixes;
use crate::skills::{self, Loaded};
use crate::ui::{self, BLUE, BOLD, CYAN, DIM, GREEN, RED, RESET, YELLOW};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    Text,
    Json,
    Github,
}

#[derive(Serialize)]
struct Report<'a> {
    path: &'a str,
    name: &'a str,
    diagnostics: &'a [Diagnostic],
    #[serde(skip_serializing_if = "<[fixes::Applied]>::is_empty")]
    fixed: &'a [fixes::Applied],
}

/// How `--fix` should behave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixMode {
    None,
    /// Pure repairs only.
    Safe,
    /// Every fix, including ones that change behaviour or permissions.
    All,
}

/// Skills that couldn't be loaded: (path, why).
pub type Unreadable = Vec<(String, String)>;
/// Fixes applied, by skill display path.
pub type FixedBySkill = Vec<(String, Vec<fixes::Applied>)>;

/// The skills `check` looks at for `target`, and the ones it couldn't read.
pub fn collect(target: Option<&str>) -> Result<(Vec<Loaded>, Unreadable)> {
    // Files that couldn't be loaded are failures too, not silently skipped.
    let mut unreadable: Vec<(String, String)> = Vec::new();
    let loaded: Vec<Loaded> = match target {
        // A directory: every skill under it. A file or a name: that skill.
        Some(t) if Path::new(t).is_dir() && !Path::new(t).join("SKILL.md").is_file() => {
            let (files, errors) = discover::skill_files(&PathBuf::from(t))?;
            unreadable.extend(errors.into_iter().map(|e| (t.to_string(), e)));
            load(
                files.into_iter().map(|p| (p, Source::Other)).collect(),
                &mut unreadable,
            )
        }
        Some(t) => vec![skills::resolve(Some(t))?],
        None => {
            let (found, errors) = skills::installed();
            unreadable.extend(errors.into_iter().map(|e| (".".to_string(), e)));
            load(
                found
                    .into_iter()
                    .filter(|f| f.source != Source::Personal)
                    .map(|f| (f.path, f.source))
                    .collect(),
                &mut unreadable,
            )
        }
    };
    Ok((loaded, unreadable))
}

/// Apply fixes to each skill, then load them again. Returns the applied
/// fixes by skill display path.
pub fn fix_all(loaded: Vec<Loaded>, mode: FixMode) -> Result<(Vec<Loaded>, FixedBySkill)> {
    let mut applied = Vec::new();
    let mut out = Vec::new();
    for l in loaded {
        if mode == FixMode::None {
            out.push(l);
            continue;
        }
        let done = fixes::apply(&l.file, &l.dir, mode == FixMode::All)?;
        let reloaded = if done.is_empty() {
            l
        } else {
            Loaded::read(l.file.clone(), l.source)?
        };
        if !done.is_empty() {
            applied.push((reloaded.display.clone(), done));
        }
        out.push(reloaded);
    }
    Ok((out, applied))
}

pub fn run(
    target: Option<String>,
    format: Format,
    strict: bool,
    quiet: bool,
    fix: FixMode,
) -> Result<bool> {
    let (loaded, unreadable) = collect(target.as_deref())?;
    let (loaded, fixed) = fix_all(loaded, fix)?;

    let results: Vec<(&Loaded, Vec<Diagnostic>)> = loaded
        .iter()
        .map(|l| {
            let mut d = l.diagnostics();
            if quiet {
                d.retain(|d| d.severity != Severity::Info);
            }
            (l, d)
        })
        .collect();
    let errors: usize = results
        .iter()
        .map(|(_, d)| count(d, Severity::Error))
        .sum::<usize>()
        + unreadable.len();
    let warnings: usize = results
        .iter()
        .map(|(_, d)| count(d, Severity::Warning))
        .sum();
    let ok = errors == 0 && (!strict || warnings == 0);

    match format {
        Format::Json => {
            for (path, why) in &unreadable {
                anstream::eprintln!("skillsdbg: couldn't read {path}: {why}");
            }
            let reports: Vec<Report> = results
                .iter()
                .map(|(l, d)| Report {
                    path: &l.display,
                    name: &l.name,
                    diagnostics: d,
                    fixed: fixed
                        .iter()
                        .find(|(p, _)| *p == l.display)
                        .map(|(_, a)| a.as_slice())
                        .unwrap_or(&[]),
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&reports)?);
        }
        Format::Github => {
            for (path, why) in &unreadable {
                println!(
                    "::error file={},title=skillsdbg unreadable::{}",
                    escape_property(path),
                    escape(why)
                );
            }
            for (l, diags) in &results {
                for d in diags {
                    let level = match d.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                        Severity::Info => "notice",
                    };
                    let mut msg = d.message.clone();
                    if let Some(h) = &d.help {
                        msg.push_str(&format!(" — {h}"));
                    }
                    println!(
                        "::{level} file={},line={},col={},title=skillsdbg {}::{}",
                        escape_property(&l.display),
                        d.span.line + 1,
                        d.span.col + 1,
                        d.code,
                        escape(&msg)
                    );
                }
            }
            summary(&results, errors, warnings);
        }
        Format::Text => {
            for (path, done) in &fixed {
                for a in done {
                    println!(
                        "{GREEN}{BOLD}fixed[{}]{RESET}{BOLD}: {}{RESET} {DIM}({path}:{}){RESET}",
                        a.code, a.title, a.line
                    );
                }
            }
            if !fixed.is_empty() {
                println!();
            }
            for (path, why) in &unreadable {
                println!("{RED}{BOLD}error[unreadable]{RESET}{BOLD}: {why}{RESET}\n {CYAN}-->{RESET} {path}\n");
            }
            if results.is_empty() && unreadable.is_empty() {
                println!("No project skills found. Pass a path or name: {BOLD}skillsdbg check ~/.claude/skills{RESET}");
                return Ok(true);
            }
            for (l, diags) in &results {
                for d in diags {
                    print_diagnostic(l, d);
                }
            }
            summary(&results, errors, warnings);
        }
    }
    Ok(ok)
}

/// Load each skill, recording the ones that can't be read.
fn load(paths: Vec<(PathBuf, Source)>, unreadable: &mut Vec<(String, String)>) -> Vec<Loaded> {
    paths
        .into_iter()
        .filter_map(|(p, src)| match Loaded::read(p.clone(), src) {
            Ok(l) => Some(l),
            Err(e) => {
                unreadable.push((p.display().to_string(), format!("{e:#}")));
                None
            }
        })
        .collect()
}

fn count(d: &[Diagnostic], s: Severity) -> usize {
    d.iter().filter(|d| d.severity == s).count()
}

fn summary(results: &[(&Loaded, Vec<Diagnostic>)], errors: usize, warnings: usize) {
    let clean = results
        .iter()
        .filter(|(_, d)| d.iter().all(|d| d.severity == Severity::Info))
        .count();
    println!(
        "{BOLD}{}{RESET} checked · {}{}{RESET} · {}{}{RESET} · {GREEN}{} clean{RESET}",
        ui::plural(results.len(), "skill", "skills"),
        if errors > 0 { RED } else { DIM },
        ui::plural(errors, "error", "errors"),
        if warnings > 0 { YELLOW } else { DIM },
        ui::plural(warnings, "warning", "warnings"),
        clean
    );
}

/// GitHub workflow command properties also need `,` and `:` escaped.
fn escape_property(s: &str) -> String {
    escape(s).replace(',', "%2C").replace(':', "%3A")
}

/// GitHub workflow commands need `%`, `\r` and `\n` escaped.
fn escape(s: &str) -> String {
    s.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

/// rustc-style: header, location, source line with carets, help.
pub fn print_diagnostic(l: &Loaded, d: &Diagnostic) {
    let (color, label) = match d.severity {
        Severity::Error => (RED, "error"),
        Severity::Warning => (YELLOW, "warning"),
        Severity::Info => (BLUE, "note"),
    };
    let head = format!(
        "{color}{BOLD}{label}[{}]{RESET}{BOLD}: {}{RESET}",
        d.code, d.message
    );
    println!("{}", ui::wrap(&head, 0, 2));
    let line_no = d.span.line + 1;
    let gutter = line_no.to_string().len();
    let file = match &d.file {
        Some(f) => format!("{} {DIM}(about {f}){RESET}", l.display),
        None => l.display.clone(),
    };
    println!(
        "{}{CYAN}-->{RESET} {file}:{line_no}:{}",
        " ".repeat(gutter),
        d.span.col + 1
    );
    let src = l
        .skill
        .source
        .lines()
        .nth(d.span.line as usize)
        .filter(|s| !s.trim().is_empty());
    if let Some(src) = src {
        let src = src.trim_end();
        println!("{} {CYAN}|{RESET}", " ".repeat(gutter));
        println!("{CYAN}{line_no} |{RESET} {}", ui::clip(src, 160));
        let start = d.span.col as usize;
        let end = if d.span.end_line == d.span.line {
            (d.span.end_col as usize).max(start + 1)
        } else {
            src.encode_utf16().count().max(start + 1)
        };
        let end = end.min(src.encode_utf16().count().max(start + 1)).min(160);
        if start < 160 {
            println!(
                "{} {CYAN}|{RESET} {}{color}{}{RESET}",
                " ".repeat(gutter),
                " ".repeat(start),
                "^".repeat(end.saturating_sub(start).max(1))
            );
        }
    }
    if let Some(h) = &d.help {
        let mut lines = h.lines();
        let indent = gutter + 9;
        if let Some(first) = lines.next() {
            let head = format!(
                "{} {CYAN}={RESET} {BOLD}help{RESET}: {first}",
                " ".repeat(gutter)
            );
            println!("{}", ui::wrap(&head, 0, indent));
        }
        for rest in lines {
            println!("{}{}", " ".repeat(indent), ui::wrap(rest, indent, indent));
        }
    }
    println!();
}
