//! `skillsdbg step`: walk through a skill run one phase at a time, the way
//! the agent processes it, pausing before each command like a breakpoint.

use anstream::{eprint, println};
use anyhow::Result;
use std::io::Write;

use skillsdbg_core::parse::SubstKind;
use skillsdbg_core::permission::Verdict;
use skillsdbg_core::render::{CommandRun, CommandStatus, Hooks, PendingCommand};
use skillsdbg_core::spec;

use crate::commands::show::{self, Target};
use crate::skills;
use crate::ui::{self, BOLD, CYAN, DIM, GREEN, RED, RESET, YELLOW};

#[derive(PartialEq)]
enum Flow {
    Step,
    Continue,
    Quit,
}

struct Pager {
    flow: Flow,
    phase: usize,
    phases: usize,
}

impl Pager {
    fn title(&mut self, title: &str, right: &str) {
        self.phase += 1;
        let left = format!(
            "{CYAN}{BOLD}{}/{}{RESET}  {BOLD}{title}{RESET}",
            self.phase, self.phases
        );
        let gap = ui::columns()
            .min(100)
            .saturating_sub(ui::width(&left) + ui::width(right) + 2);
        println!("\n{left}{}{DIM}{right}{RESET}", " ".repeat(gap.max(2)));
    }

    /// Wait for the user between phases. Returns false to stop.
    fn pause(&mut self) -> bool {
        if self.flow != Flow::Step {
            return self.flow != Flow::Quit;
        }
        eprint!("\n  {DIM}↵ next · c continue · q quit{RESET} ");
        let _ = std::io::stderr().flush();
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        match line.trim() {
            "q" | "quit" => {
                self.flow = Flow::Quit;
                false
            }
            "c" | "continue" => {
                self.flow = Flow::Continue;
                true
            }
            _ => true,
        }
    }
}

pub fn run(t: Target, no_pause: bool) -> Result<bool> {
    let l = skills::resolve(t.skill.as_deref())?;
    let args = t.args();
    let interactive = ui::interactive() && !no_pause;
    let mut p = Pager {
        flow: if interactive {
            Flow::Step
        } else {
            Flow::Continue
        },
        phase: 0,
        phases: 5,
    };
    // Phases 1-3 don't depend on commands: render once without running them.
    let dry_opts = crate::skills::RunOptions {
        exec: false,
        ..t.opts()
    };
    let dry = l.render(&args, dry_opts, &mut |_: &str| false);

    println!(
        "{BOLD}skillsdbg step{RESET} {} {DIM}· {}{RESET}",
        l.name, l.display
    );

    // 1. Listing.
    let listing = &dry.listing;
    p.title(
        "Before it runs: the one line the agent always sees",
        &if listing.hidden {
            "hidden".to_string()
        } else {
            format!("~{} tokens", listing.tokens)
        },
    );
    println!("  {}", ui::wrap(&ui::clip(&listing.text, 600), 2, 4));
    if listing.hidden {
        let note = format!(
            "{YELLOW}disable-model-invocation: true{RESET}{DIM}: the model never sees this line; only you can run it with /{}{RESET}",
            l.name
        );
        println!("  {}", ui::wrap(&note, 2, 2));
    } else {
        println!(
            "  {}",
            ui::wrap(&format!("{DIM}The agent picks the skill from this line alone; the body below isn't loaded yet.{RESET}"), 2, 2)
        );
    }
    if listing.truncated {
        println!(
            "  {YELLOW}Cut at {} characters: the agent never sees the rest of the description.{RESET}",
            spec::LISTING_MAX
        );
    }
    if !p.pause() {
        return Ok(true);
    }

    // 2. Invocation.
    let invocation = if args.is_empty() {
        format!("/{}", l.name)
    } else {
        format!("/{} {args}", l.name)
    };
    p.title("You type", &invocation);
    let named = l.skill.frontmatter.list("arguments");
    let max_index = l
        .skill
        .substitutions
        .iter()
        .filter_map(|s| match s.kind {
            SubstKind::Index(n) | SubstKind::Positional(n) => Some(n + 1),
            _ => None,
        })
        .chain(std::iter::once(named.len()))
        .chain(std::iter::once(dry.positional.len()))
        .max()
        .unwrap_or(0);
    println!("  {}  = {}", ui::pad("$ARGUMENTS", 12), quoted(&args));
    for i in 0..max_index.min(12) {
        let name = named
            .get(i)
            .map(|n| format!("  {DIM}(${n}){RESET}"))
            .unwrap_or_default();
        println!(
            "  {}  = {}{name}",
            ui::pad(&format!("${i}"), 12),
            dry.positional.get(i).map(|v| quoted(v)).unwrap_or_else(|| {
                if i < named.len() {
                    format!(
                        "{YELLOW}not given{RESET} {DIM}(${} is empty){RESET}",
                        named[i]
                    )
                } else {
                    format!("{YELLOW}not given{RESET} {DIM}(${i} stays as written){RESET}")
                }
            })
        );
    }
    if let Some(hint) = l.skill.frontmatter.argument_hint() {
        println!("  {DIM}argument-hint: {hint}{RESET}");
    }
    if !p.pause() {
        return Ok(true);
    }

    // 3. Substitutions.
    let subs: Vec<_> = dry.replacements.iter().collect();
    p.title(
        "Placeholders filled",
        &ui::plural(subs.len(), "replacement", "replacements"),
    );
    if subs.is_empty() && !dry.appended_arguments {
        println!(
            "  {DIM}None: the body has no $ARGUMENTS, $0 or ${{CLAUDE_…}} placeholders.{RESET}"
        );
    }
    for r in &subs {
        let value = if !r.received {
            format!("{YELLOW}stays as written{RESET} {DIM}(no argument at that position){RESET}")
        } else if r.value.is_empty() {
            format!("{YELLOW}nothing{RESET}")
        } else {
            format!("{CYAN}{}{RESET}", ui::clip(&r.value, 60))
        };
        let inside = if r.in_command {
            format!("  {DIM}inside a command{RESET}")
        } else {
            String::new()
        };
        let text_w = 20usize.max(ui::width(&r.text));
        let row = format!(
            "  {DIM}line {}{RESET}  {} → {value}{inside}",
            ui::rpad(&r.line.to_string(), 3),
            ui::pad(&r.text, text_w)
        );
        println!("{}", ui::wrap(&row, 0, 13 + text_w + 3));
    }
    if dry.appended_arguments {
        println!(
            "  {YELLOW}No placeholder takes the arguments, so the agent appends them at the end: ARGUMENTS: {args}{RESET}"
        );
    }
    if !p.pause() {
        return Ok(true);
    }

    // 4. Commands: each one a breakpoint.
    let cwd = show::here();
    p.title(
        "Commands run",
        &if dry.commands.is_empty() {
            "none".to_string()
        } else if t.exec {
            format!("in {cwd}")
        } else {
            "dry run (add --exec)".to_string()
        },
    );
    if dry.commands.is_empty() {
        println!(
            "  {DIM}No !`command` blocks: nothing runs before the model reads the skill.{RESET}"
        );
    }
    let ask = t.exec && p.flow == Flow::Step;
    let mut hooks = Breakpoints {
        run_all: !ask,
        quit: false,
        shell: dry.shell,
    };
    let rendered = l.render(&args, t.opts(), &mut hooks);
    if let Some(why) = &rendered.aborted {
        show::aborted(&rendered, why);
        return Ok(false);
    }
    if !p.pause() {
        return Ok(true);
    }

    // 5. Final text.
    p.title(
        "What the model reads",
        &format!("~{} tokens", ui::tokens(spec::tokens(&rendered.output))),
    );
    println!("{}", ui::rule());
    show::print_output(&rendered);
    println!("{}", ui::rule());
    show::footer(&l, &rendered, t.exec);
    Ok(true)
}

fn quoted(s: &str) -> String {
    if s.is_empty() {
        format!("{YELLOW}nothing{RESET}")
    } else {
        format!("{CYAN}\"{}\"{RESET}", ui::clip(s, 70))
    }
}

/// Phase 4's hooks: pause before each command (a breakpoint), and print
/// each result as soon as it's known.
struct Breakpoints {
    run_all: bool,
    quit: bool,
    shell: skillsdbg_core::exec::Shell,
}

impl Hooks for Breakpoints {
    fn before(&mut self, cmd: &PendingCommand) -> bool {
        if self.quit {
            return false;
        }
        let shown = ui::clip(&cmd.command.replace('\n', "; "), ui::columns().min(100) - 6);
        if self.run_all {
            println!("  {CYAN}▶{RESET} {shown}");
            return true;
        }
        eprint!("  {CYAN}●{RESET} {BOLD}{shown}{RESET}\n    {DIM}↵ run · s skip · a run all · q stop{RESET} ");
        let _ = std::io::stderr().flush();
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        match line.trim() {
            "s" | "skip" => false,
            "a" | "all" => {
                self.run_all = true;
                true
            }
            "q" | "quit" | "stop" => {
                self.quit = true;
                false
            }
            _ => true,
        }
    }

    fn after(&mut self, c: &CommandRun) {
        let width = ui::columns().min(100);
        let cmd = ui::clip(
            &c.command.replace('\n', "; "),
            width.saturating_sub(40).max(30),
        );
        let line_no = ui::rpad(&c.line.to_string(), 3);
        let permission = match &c.permission {
            Verdict::Allowed => String::new(),
            Verdict::NotAllowed { subcommand } => {
                format!(
                    "  {YELLOW}not pre-approved: `{}`{RESET}",
                    ui::clip(subcommand, 40)
                )
            }
            Verdict::Denied { rule, .. } => format!("  {RED}denied by {rule}{RESET}"),
            Verdict::Ask { rule, .. } => format!("  {RED}ask rule {rule}{RESET}"),
        };
        let (mark, detail) = match &c.status {
            CommandStatus::NotRun => {
                let row = format!(
                    "  {DIM}line {line_no}{RESET}  {cmd}  {DIM}→ not run{RESET}{permission}"
                );
                println!("{}", ui::wrap(&row, 0, 12));
                return;
            }
            CommandStatus::Ran { exit, ms } if !c.status.fails_in(&c.command, self.shell) => {
                (format!("{GREEN}✓{RESET}"), format!("exit {exit} · {ms} ms"))
            }
            CommandStatus::Ran { exit, ms } => (
                format!("{RED}✗{RESET}"),
                format!("{RED}exit {exit}{RESET} · {ms} ms"),
            ),
            CommandStatus::TimedOut { ms } => (
                format!("{RED}✗{RESET}"),
                format!("{RED}timed out{RESET} after {} s", ms / 1000),
            ),
            CommandStatus::Failed { error } => (format!("{RED}✗{RESET}"), error.clone()),
        };
        println!("  {DIM}line {line_no}{RESET}  {mark} {cmd}  {DIM}{detail}{RESET}");
        let out = c.output.trim_end();
        for line in out.lines().take(3) {
            println!(
                "            {DIM}│ {}{RESET}",
                ui::clip(line, width.saturating_sub(15))
            );
        }
        let more = out.lines().count().saturating_sub(3);
        if more > 0 {
            println!("            {DIM}│ … {more} more lines{RESET}");
        }
    }
}
