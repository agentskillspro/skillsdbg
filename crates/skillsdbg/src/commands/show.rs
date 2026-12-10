//! `skillsdbg show`: the exact text the agent hands the model when a skill
//! runs, with everything the agent filled in highlighted.

use anstream::{eprintln, println};
use anyhow::Result;
use std::time::Duration;

use skillsdbg_core::permission::Verdict;
use skillsdbg_core::render::{CommandRun, CommandStatus, Rendered};
use skillsdbg_core::{spec, Severity};

use crate::skills::{self, Loaded, RunOptions};
use crate::ui::{self, BOLD, COMMAND, CYAN, DIM, FILLED, GREEN, RED, RESET, YELLOW};

/// What to render.
pub struct Target {
    pub skill: Option<String>,
    pub args: Vec<String>,
    /// The argument string exactly as typed after `/name` (wins over `args`).
    pub raw_args: Option<String>,
    pub exec: bool,
    pub timeout: Duration,
    pub auto_mode: bool,
}

impl Target {
    pub fn opts(&self) -> RunOptions {
        RunOptions {
            exec: self.exec,
            timeout: self.timeout,
            auto_mode: self.auto_mode,
        }
    }

    pub fn args(&self) -> String {
        self.raw_args
            .clone()
            .unwrap_or_else(|| skills::join_args(&self.args))
    }
}

pub fn run(t: Target, json: bool) -> Result<bool> {
    let loaded = skills::resolve(t.skill.as_deref())?;
    let args = t.args();
    if json {
        let trace = loaded.trace(&args, t.opts(), &mut |_: &str| true);
        println!("{}", serde_json::to_string_pretty(&trace)?);
        return Ok(trace.aborted.is_none());
    }
    let rendered = loaded.render(&args, t.opts(), &mut |_: &str| true);
    let ok = rendered.aborted.is_none();
    if !ui::stdout_tty() {
        // Piped: just the text, so `skillsdbg show x > out.md` works. An
        // aborted skill delivers nothing, so print nothing.
        match &rendered.aborted {
            None => print!("{}", rendered.output),
            Some(why) => eprintln!(
                "skillsdbg: the agent would abort this skill, so the model gets nothing: {why}\n  (use --json to see the partial text)"
            ),
        }
        return Ok(ok);
    }

    header(&loaded, &args, &rendered, t.exec);
    println!("{}", ui::rule());
    print_output(&rendered);
    println!("{}", ui::rule());
    footer(&loaded, &rendered, t.exec);
    Ok(ok)
}

/// `/name args · ~N tokens · …`
pub fn header(l: &Loaded, args: &str, r: &Rendered, exec: bool) {
    let invocation = if args.is_empty() {
        format!("/{}", l.name)
    } else {
        format!("/{} {args}", l.name)
    };
    let mut bits = vec![format!("~{} tokens", ui::tokens(spec::tokens(&r.output)))];
    let not_run = r
        .commands
        .iter()
        .filter(|c| matches!(c.status, CommandStatus::NotRun))
        .count();
    if !r.commands.is_empty() {
        bits.push(if exec {
            ui::plural(r.commands.len() - not_run, "command ran", "commands ran")
        } else {
            format!(
                "{} {YELLOW}not run{RESET} (add --exec)",
                ui::plural(r.commands.len(), "command", "commands")
            )
        });
    }
    let head = format!(
        "{BOLD}{invocation}{RESET}  {DIM}·{RESET}  {}  {DIM}·  {}{RESET}",
        bits.join(&format!("  {DIM}·{RESET}  ")),
        l.display
    );
    println!("{}", ui::wrap(&head, 0, 2));
    if let Some(why) = &r.aborted {
        aborted(r, why);
    }
}

/// The command that stops the skill, if any: one that failed, or one the
/// permission check stopped before it ran.
pub fn culprit(r: &Rendered) -> Option<&CommandRun> {
    r.aborted.as_ref()?;
    r.commands
        .iter()
        .find(|c| c.status.fails_in(&c.command, r.shell))
        .or_else(|| {
            r.commands.iter().find(|c| {
                matches!(c.status, CommandStatus::NotRun)
                    && !matches!(c.permission, Verdict::Allowed)
            })
        })
}

/// The red "the agent stops here" block.
pub fn aborted(r: &Rendered, why: &str) {
    let head = format!("{RED}{BOLD}✗ The agent would abort this skill:{RESET} {RED}{why}{RESET}");
    println!("\n{}", ui::wrap(&head, 0, 2));
    if let Some(c) = culprit(r) {
        let lines: Vec<&str> = c.output.trim_end().lines().collect();
        for line in &lines[lines.len().saturating_sub(4)..] {
            println!("  {DIM}│{RESET} {}", ui::wrap(line, 4, 4));
        }
        let fix = match &c.permission {
            Verdict::NotAllowed { subcommand } => format!(
                "The model never sees the skill. Pre-approve the command: allowed-tools: {BOLD}{}{RESET} (line {}).",
                skillsdbg_core::check::suggest_allow(subcommand),
                c.line
            ),
            Verdict::Denied { rule, .. } | Verdict::Ask { rule, .. } => format!(
                "The model never sees the skill. Your permission settings block it ({rule}); change the command or the rule (line {}).",
                c.line
            ),
            Verdict::Allowed => format!(
                "The model never sees the skill. If failure is fine, end the command with {BOLD}|| true{RESET} (line {}).",
                c.line
            ),
        };
        println!("  {}", ui::wrap(&fix, 2, 2));
    }
    println!();
}

/// The rendered text with a gutter; filled-in values and command output
/// highlighted.
pub fn print_output(r: &Rendered) {
    let mut marks: Vec<(usize, usize, String)> = Vec::new();
    for x in &r.replacements {
        if let Some((a, b)) = x.at {
            if !x.received {
                // No argument at this position: it stays as written.
                marks.push((
                    a,
                    b,
                    format!(
                        "{YELLOW}{}{RESET}{DIM}⟨no argument⟩{RESET}",
                        &r.output[a..b]
                    ),
                ));
            } else if a == b {
                marks.push((a, b, format!("{DIM}⟨{} empty⟩{RESET}", x.text)));
            } else {
                marks.push((a, b, format!("{FILLED}{}{RESET}", &r.output[a..b])));
            }
        }
    }
    for c in &r.commands {
        let (a, b) = c.at;
        let text = &r.output[a..b];
        let styled = match c.status {
            CommandStatus::NotRun => format!("{COMMAND}{text}{RESET}"),
            _ if c.status.fails_in(&c.command, r.shell) => format!("{RED}{text}{RESET}"),
            _ if text.is_empty() => format!("{DIM}⟨no output⟩{RESET}"),
            _ => text
                .split('\n')
                .map(|l| format!("{COMMAND}{l}{RESET}"))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        marks.push((a, b, styled));
    }
    marks.sort_by_key(|m| m.0);
    let mut out = String::new();
    let mut at = 0;
    for (a, b, styled) in marks {
        if a < at {
            continue;
        }
        out.push_str(&r.output[at..a]);
        out.push_str(&styled);
        at = b;
    }
    out.push_str(&r.output[at..]);
    if r.appended_arguments {
        if let Some(i) = out.rfind("\n\nARGUMENTS: ") {
            let (head, tail) = out.split_at(i + 2);
            out = format!("{head}{FILLED}{tail}{RESET}");
        }
    }
    for line in out.trim_end_matches('\n').split('\n') {
        // Wrap long lines inside the gutter instead of letting the terminal
        // wrap them to column 0.
        let wrapped = ui::wrap(line, 2, 2).replace("\n  ", &format!("\n{DIM}│{RESET} "));
        println!("{DIM}│{RESET} {wrapped}");
    }
}

/// What happened, what's on demand, what to fix.
pub fn footer(l: &Loaded, r: &Rendered, exec: bool) {
    // One entry per placeholder: `$0 → prod (lines 9, 18)`.
    let mut groups: Vec<(&str, &str, bool, Vec<u32>)> = Vec::new();
    for x in r.replacements.iter().filter(|x| !x.in_command) {
        match groups.iter_mut().find(|g| g.0 == x.text && g.1 == x.value) {
            Some(g) => g.3.push(x.line),
            None => groups.push((&x.text, &x.value, x.received, vec![x.line])),
        }
    }
    let home = crate::discover::home_dir();
    let filled: Vec<String> = groups
        .iter()
        .take(6)
        .map(|(text, value, received, lines)| {
            let lines = format!(
                "{} {}",
                if lines.len() == 1 { "line" } else { "lines" },
                lines
                    .iter()
                    .map(|l| l.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            if !received {
                format!(
                    "{YELLOW}{text} stays as written (no argument){RESET} {DIM}({lines}){RESET}"
                )
            } else if value.is_empty() {
                format!("{YELLOW}{text} → nothing{RESET} {DIM}({lines}){RESET}")
            } else {
                let shown = match &home {
                    Some(h) => value.replace(&*h.to_string_lossy(), "~"),
                    None => value.to_string(),
                };
                format!(
                    "{text} → {CYAN}{}{RESET} {DIM}({lines}){RESET}",
                    ui::clip(&shown, 48)
                )
            }
        })
        .collect();
    let mut filled = filled;
    if groups.len() > 6 {
        filled.push(format!("{DIM}+{} more{RESET}", groups.len() - 6));
    }
    if !filled.is_empty() {
        println!(
            "{BOLD}Filled in{RESET}  {}",
            ui::wrap(&filled.join(", "), 11, 11)
        );
    }
    if r.appended_arguments {
        println!(
            "{BOLD}Arguments{RESET}  {}",
            ui::wrap(
                &format!("{YELLOW}no placeholder in the skill, so the agent appended them at the end as ARGUMENTS: …{RESET}"),
                11,
                11
            )
        );
    }
    if !r.commands.is_empty() {
        let parts: Vec<String> = r
            .commands
            .iter()
            .map(|c| {
                let cmd = ui::clip(&c.command.replace('\n', "; "), 40);
                match &c.status {
                    CommandStatus::NotRun if !matches!(c.permission, Verdict::Allowed) => {
                        format!(
                            "{YELLOW}{cmd} not pre-approved{RESET} {DIM}(line {}){RESET}",
                            c.line
                        )
                    }
                    CommandStatus::NotRun => format!("{DIM}{cmd} (line {}){RESET}", c.line),
                    CommandStatus::Ran { exit, ms } if !c.status.fails_in(&c.command, r.shell) => {
                        format!("{GREEN}✓{RESET} {cmd} {DIM}exit {exit}, {ms} ms{RESET}")
                    }
                    CommandStatus::Ran { exit, .. } => format!("{RED}✗ {cmd} exit {exit}{RESET}"),
                    CommandStatus::TimedOut { ms } => {
                        format!("{RED}✗ {cmd} timed out after {} s{RESET}", ms / 1000)
                    }
                    CommandStatus::Failed { error } => format!("{RED}✗ {cmd}: {error}{RESET}"),
                }
            })
            .collect();
        println!(
            "{BOLD}Commands{RESET}   {}",
            ui::wrap(&parts.join(&format!("{DIM} ·{RESET} ")), 11, 11)
        );
        if !exec {
            let note = format!(
                "{DIM}Not run. The agent runs them in your project ({}); add --exec to run them here.{RESET}",
                here()
            );
            println!("           {}", ui::wrap(&note, 11, 11));
        }
    }
    if !r.resources.is_empty() {
        println!("{BOLD}On demand{RESET}  {DIM}the agent opens these only if it decides to{RESET}");
        let w = r
            .resources
            .iter()
            .map(|x| x.path.chars().count())
            .max()
            .unwrap_or(0)
            .min(48);
        for res in r.resources.iter().take(12) {
            let size = res
                .tokens
                .map(|t| format!("~{} tokens", ui::tokens(t)))
                .unwrap_or_else(|| format!("{} KB", res.bytes.div_ceil(1024)));
            let note = if res.linked {
                String::new()
            } else {
                format!("  {YELLOW}never mentioned: the agent won't know it's there{RESET}")
            };
            let line = format!(
                "{}  {DIM}{}{RESET}{note}",
                ui::pad(&ui::clip(&res.path, 48), w),
                ui::rpad(&size, 12)
            );
            println!("           {}", ui::wrap(&line, 11, 13 + w + 12));
        }
        if r.resources.len() > 12 {
            println!(
                "           {DIM}… and {} more{RESET}",
                r.resources.len() - 12
            );
        }
    }
    let diags = l.diagnostics();
    let errors = diags
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = diags
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count();
    if errors + warnings > 0 {
        println!(
            "{BOLD}Problems{RESET}   {}{}{RESET}, {}{}{RESET} → {BOLD}skillsdbg check {}{RESET}",
            if errors > 0 { RED } else { DIM },
            ui::plural(errors, "error", "errors"),
            if warnings > 0 { YELLOW } else { DIM },
            ui::plural(warnings, "warning", "warnings"),
            ui::shell_quote(&l.name)
        );
    }
}

/// The current directory, `~/`-relative when possible.
pub fn here() -> String {
    let cwd = std::env::current_dir().unwrap_or_default();
    crate::discover::display_path(
        &cwd,
        std::path::Path::new("\0"),
        crate::discover::home_dir().as_deref(),
    )
}
