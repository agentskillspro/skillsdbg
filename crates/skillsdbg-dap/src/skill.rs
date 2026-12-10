//! Debugging an Agent Skill (SKILL.md) with `skillsdbg-core`.
//!
//! A skill run is a sequence of [`Step`]s, in the order the agent processes
//! them: the listing line, the arguments, each `$placeholder` in the body
//! and each !`command` (in file order), and finally the text the model
//! reads. Each step has a line in SKILL.md, so the editor shows where the
//! run is, and breakpoints on those lines stop it.
//!
//! The run is one call to
//! [`render::render_with`](skillsdbg_core::render::render_with) on its own
//! thread, with a [`Hooks`] implementation in the loop: `before` each
//! command it walks the steps up to that command, stopping where the
//! debugger asks to, and says whether to run it; `after` it streams the
//! result to the Debug Console and adds it to "Results so far". Commands,
//! permission checks, aborts and the final text are all core's: the adapter
//! never runs or patches anything itself.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use skillsdbg_core::check::{self, Diagnostic};
use skillsdbg_core::exec;
use skillsdbg_core::parse::{self, Skill, SubstKind};
use skillsdbg_core::permission::{Rules, Verdict};
use skillsdbg_core::render::{
    self, CommandRun, CommandStatus, Exec, Hooks, Invocation, PendingCommand, Rendered, Replacement,
};
use skillsdbg_core::spec;

use crate::protocol::{Event, LaunchArguments};
use crate::server::Outbox;
use crate::{Breakpoint, Scope, Source, StackFrame, Variable};

/// Variables references of the scopes shown at each stop.
pub mod scope {
    pub const ARGUMENTS: i64 = 11;
    pub const VARIABLES: i64 = 12;
    pub const COMMAND: i64 = 13;
    pub const RESULTS: i64 = 14;
    pub const LISTING: i64 = 15;
    pub const DIAGNOSTICS: i64 = 16;
    pub const OUTPUT: i64 = 17;
    pub const PLACEHOLDERS: i64 = 18;
    /// `RESULT + i`: the details of the i-th command result.
    pub const RESULT: i64 = 1000;
}

/// The variables the agent fills in, in the order they are shown.
const SKILL_VARIABLES: &[&str] = &[
    "CLAUDE_SKILL_DIR",
    "CLAUDE_SESSION_ID",
    "CLAUDE_PROJECT_DIR",
    "CLAUDE_EFFORT",
];

/// What to debug, resolved from the launch request.
#[derive(Debug, Clone)]
pub struct SkillConfig {
    /// Absolute path of SKILL.md.
    pub skill_md: PathBuf,
    /// The argument string, as typed after `/name`.
    pub args: String,
    /// Run the !`commands` for real.
    pub exec: bool,
    /// Where commands run (absolute).
    pub project_dir: PathBuf,
    pub stop_on_entry: bool,
    pub session_id: String,
    pub timeout: Duration,
    /// Simulate auto mode: a command that isn't allowed doesn't abort.
    pub auto_mode: bool,
    /// Bash permission rules from the user's and the project's settings.
    pub rules: Rules,
}

impl SkillConfig {
    pub fn from_launch(launch: &LaunchArguments) -> Result<Self, String> {
        let here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let project_dir = match launch.cwd.as_deref().filter(|c| !c.trim().is_empty()) {
            Some(cwd) => {
                let p = here.join(cwd);
                if !p.is_dir() {
                    return Err(format!("cwd `{cwd}` is not a directory"));
                }
                p
            }
            None => here.clone(),
        };
        let project_dir = project_dir.canonicalize().unwrap_or(project_dir);
        let skill = launch
            .skill_path()
            .ok_or("launch needs `skill`: a SKILL.md or a skill folder")?;
        let mut skill_md = project_dir.join(&skill);
        if skill_md.is_dir() {
            skill_md = skill_md.join("SKILL.md");
        }
        if !skill_md.is_file() {
            return Err(format!(
                "No skill at `{skill}` (looked for {})",
                skill_md.display()
            ));
        }
        let skill_md = skill_md.canonicalize().unwrap_or(skill_md);
        let timeout = launch
            .timeout
            .filter(|t| t.is_finite() && *t > 0.0)
            .map(Duration::from_secs_f64)
            .unwrap_or(exec::DEFAULT_TIMEOUT);
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        Ok(Self {
            skill_md,
            args: launch.skill_arguments(),
            exec: launch.exec_commands(),
            rules: Rules::load(&project_dir, home.as_deref()),
            project_dir,
            stop_on_entry: launch.stop_on_entry,
            session_id: launch
                .session_id
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(session_id),
            timeout,
            auto_mode: launch.auto_mode.unwrap_or(false),
        })
    }
}

/// A fresh session id, in the same format as the CLI's.
pub fn session_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mixed = nanos ^ ((std::process::id() as u128) << 64);
    format!("skillsdbg-{:016x}", (mixed as u64) ^ ((mixed >> 64) as u64))
}

/// What the agent is doing at a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    /// The one line the agent always has in context.
    Listing,
    /// `/name args` split into `$ARGUMENTS`, `$0`, ...
    Arguments,
    /// A placeholder in the body (index into [`Skill::substitutions`]).
    /// Placeholders inside a command belong to the command's step, and
    /// escaped ones (`\$1`) are plain text, so neither is a step.
    Substitution(usize),
    /// A !`command` (index into [`Skill::commands`]).
    Command(usize),
    /// The text the model reads.
    Output,
}

/// One stopping point, with its place in SKILL.md (1-based lines).
#[derive(Debug, Clone)]
pub struct Step {
    pub phase: Phase,
    pub name: String,
    pub line: u32,
    pub end_line: u32,
}

impl Step {
    fn covers(&self, line: u32) -> bool {
        (self.line..=self.end_line).contains(&line)
    }
}

/// The steps of a run of `skill`, in the order the agent goes through them.
pub fn steps(skill: &Skill) -> Vec<Step> {
    let fm = &skill.frontmatter;
    let key_line = |k: &str| fm.key(k).map(|k| k.span.line + 1);
    let args_line = key_line("argument-hint")
        .or_else(|| key_line("arguments"))
        .unwrap_or(1);
    let mut out = vec![
        Step {
            phase: Phase::Listing,
            name: "Listing".into(),
            line: key_line("description").unwrap_or(1),
            end_line: key_line("description").unwrap_or(1),
        },
        Step {
            phase: Phase::Arguments,
            name: "Arguments".into(),
            line: args_line,
            end_line: args_line,
        },
    ];
    let inside = |pos: usize| skill.commands.iter().any(|c| pos >= c.start && pos < c.end);
    let mut body: Vec<(usize, Step)> = Vec::new();
    for (i, s) in skill.substitutions.iter().enumerate() {
        if s.escaped || inside(s.start) {
            continue;
        }
        body.push((
            s.start,
            Step {
                phase: Phase::Substitution(i),
                name: format!("Substitute {}", s.text),
                line: s.span.line + 1,
                end_line: s.span.line + 1,
            },
        ));
    }
    for (k, c) in skill.commands.iter().enumerate() {
        body.push((
            c.start,
            Step {
                phase: Phase::Command(k),
                name: format!("!`{}`", clip(first_line(&c.command), 60)),
                line: c.span.line + 1,
                end_line: c.span.end_line.max(c.span.line) + 1,
            },
        ));
    }
    body.sort_by_key(|(pos, _)| *pos);
    out.extend(body.into_iter().map(|(_, s)| s));
    let last = skill.source.lines().count().max(1) as u32;
    out.push(Step {
        phase: Phase::Output,
        name: "Output: what the model reads".into(),
        line: last,
        end_line: last,
    });
    out
}

/// Verify breakpoints on `lines` against `steps`.
pub fn verify_breakpoints(steps: &[Step], lines: &[u32]) -> Vec<Breakpoint> {
    lines
        .iter()
        .enumerate()
        .map(|(i, &line)| {
            let step = steps.iter().find(|s| s.covers(line));
            Breakpoint {
                id: Some(i as i64 + 1),
                verified: step.is_some(),
                line: Some(line),
                message: Some(match step {
                    Some(s) => format!("Stops at: {}", s.name),
                    None => "Nothing runs on this line: breakpoints stop on $placeholders, !`commands`, the description (listing), argument-hint and the last line (output)".into(),
                }),
            }
        })
        .collect()
}

/// How the debugger is asked to go on from a stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resume {
    Continue,
    /// The next step, merging placeholders on the same line.
    Next,
    /// The very next step.
    StepIn,
    /// Run to the output.
    StepOut,
    /// Stop debugging: run no more commands.
    Disconnect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Entry,
    Run,
    Next { line: u32 },
    StepIn,
    StepOut,
}

/// What the permission check said, in a few words.
pub fn verdict_text(v: &Verdict) -> String {
    match v {
        Verdict::Allowed => "allowed".into(),
        Verdict::NotAllowed { subcommand } => format!(
            "not allowed: `{subcommand}` isn't covered by allowed-tools, your settings or the read-only commands"
        ),
        Verdict::Denied { subcommand, rule } => {
            format!("denied: `{subcommand}` matches the deny rule {rule}")
        }
        Verdict::Ask { subcommand, rule } => format!(
            "ask: `{subcommand}` matches the ask rule {rule}, and injected commands can't ask"
        ),
    }
}

/// A command the run reached.
#[derive(Debug, Clone)]
pub struct Ran {
    /// Index into [`Skill::commands`].
    pub index: usize,
    /// Core's result: status, merged output, permission verdict.
    pub run: CommandRun,
    /// Why it didn't run, when it didn't.
    pub skipped: Option<String>,
}

impl Ran {
    /// This command is why the agent aborts the skill (it failed, or the
    /// permission check stopped it), as core decided.
    pub fn fails(&self) -> bool {
        self.run.aborts
    }

    /// One line: `✓ exit 0 · 12 ms`.
    pub fn summary(&self) -> String {
        match &self.run.status {
            CommandStatus::NotRun if self.fails() => format!(
                "✗ permission check: {}: the agent aborts the skill",
                verdict_text(&self.run.permission)
            ),
            CommandStatus::NotRun => {
                format!("not run: {}", self.skipped.as_deref().unwrap_or("skipped"))
            }
            CommandStatus::Ran { exit, ms } if self.fails() => {
                format!("✗ exit {exit} · {ms} ms: the agent aborts the skill")
            }
            CommandStatus::Ran { exit: 0, ms } => format!("✓ exit 0 · {ms} ms"),
            CommandStatus::Ran { exit, ms } => {
                format!("✓ exit {exit} · {ms} ms (no match, not a failure)")
            }
            CommandStatus::TimedOut { ms } => {
                format!("✗ timed out after {ms} ms: the agent aborts the skill")
            }
            CommandStatus::Failed { error } => {
                format!("✗ {error}: the agent aborts the skill")
            }
        }
    }
}

/// What the run has done so far.
#[derive(Debug, Default)]
pub struct State {
    /// The step the run is at (index into [`SkillSession::steps`]).
    pub step: Option<usize>,
    /// Stopped and waiting for a [`Resume`].
    pub paused: bool,
    pub reason: Option<String>,
    /// Commands reached so far, in order.
    pub results: Vec<Ran>,
    /// Why the agent aborts the skill: a summary while the run goes on,
    /// then core's error message once it is done.
    pub aborted: Option<String>,
    pub started: bool,
    pub finished: bool,
    /// Core's result, once the run is done.
    pub rendered: Option<Rendered>,
}

/// One skill being debugged: what was parsed, and the run's state.
pub struct SkillSession {
    pub config: SkillConfig,
    pub skill: Skill,
    pub name: String,
    pub skill_dir: PathBuf,
    /// A dry render: listing, arguments, substitutions, and every command
    /// after substitution with its permission verdict.
    pub dry: Rendered,
    pub diagnostics: Vec<Diagnostic>,
    pub steps: Vec<Step>,
    state: Mutex<State>,
    breakpoints: Mutex<Vec<(i64, u32)>>,
    expanded: Mutex<HashMap<String, Option<String>>>,
    pause: AtomicBool,
    /// Shared with the running command, so Stop kills it.
    cancelled: std::sync::Arc<AtomicBool>,
    terminated: AtomicBool,
}

impl SkillSession {
    pub fn load(config: SkillConfig) -> Result<Self, String> {
        let source = std::fs::read_to_string(&config.skill_md)
            .map_err(|e| format!("Can't read {}: {e}", config.skill_md.display()))?;
        let skill = parse::parse(&source);
        let skill_dir = check::skill_dir(&config.skill_md);
        let diagnostics = check::check(&skill, Some(&skill_dir));
        let name = skill
            .frontmatter
            .name()
            .or_else(|| {
                skill_dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "skill".into());
        let dry = render::render(
            &skill,
            &invocation(&config, &skill, &skill_dir, Exec::DryRun),
        );
        let mut session = Self {
            config,
            dry,
            steps: steps(&skill),
            skill,
            name,
            skill_dir,
            diagnostics,
            state: Mutex::new(State::default()),
            breakpoints: Mutex::new(Vec::new()),
            expanded: Mutex::new(HashMap::new()),
            pause: AtomicBool::new(false),
            cancelled: std::sync::Arc::new(AtomicBool::new(false)),
            terminated: AtomicBool::new(false),
        };
        // Name steps after what they do in this run.
        let names: Vec<Option<String>> = session
            .steps
            .iter()
            .map(|step| match step.phase {
                Phase::Substitution(i) => session.replacement(i).map(|r| {
                    if r.received {
                        format!("{} → {}", r.text, clip(&quote(&r.value), 50))
                    } else {
                        format!("{} stays as written (no argument)", r.text)
                    }
                }),
                Phase::Command(k) => session
                    .dry
                    .commands
                    .get(k)
                    .map(|c| format!("!`{}`", clip(first_line(&c.command), 60))),
                _ => None,
            })
            .collect();
        for (step, name) in session.steps.iter_mut().zip(names) {
            if let Some(name) = name {
                step.name = name;
            }
        }
        Ok(session)
    }

    /// What substitution `i` became in this run (escaped ones have none).
    fn replacement(&self, i: usize) -> Option<&Replacement> {
        let s = self.skill.substitutions.get(i)?;
        if s.escaped {
            return None;
        }
        let k = self.skill.substitutions[..i]
            .iter()
            .filter(|s| !s.escaped)
            .count();
        self.dry.replacements.get(k)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// The run stopped going through steps: debugging was stopped, or the
    /// skill aborted.
    fn halted(&self) -> bool {
        self.cancelled() || self.lock().aborted.is_some()
    }

    /// A snapshot of what the run has done so far.
    pub fn with_state<T>(&self, f: impl FnOnce(&State) -> T) -> T {
        f(&self.lock())
    }

    /// The text the model reads: core's, once the run is done. Before
    /// that, the dry render with the outputs of the commands run so far in
    /// place of their markers (the text between commands doesn't depend on
    /// them).
    pub fn output(&self) -> String {
        let st = self.lock();
        if let Some(r) = &st.rendered {
            return r.output.clone();
        }
        let dry = &self.dry;
        let mut out = String::with_capacity(dry.output.len());
        let mut pos = 0;
        for (k, c) in dry.commands.iter().enumerate() {
            let (a, b) = c.at;
            if a < pos || b > dry.output.len() {
                continue;
            }
            out.push_str(&dry.output[pos..a]);
            match st.results.get(k).map(|r| &r.run) {
                Some(run) if !matches!(run.status, CommandStatus::NotRun) => {
                    out.push_str(run.output.trim_end())
                }
                _ => out.push_str(&dry.output[a..b]),
            }
            pos = b;
        }
        out.push_str(&dry.output[pos..]);
        out
    }

    fn invocation(&self, exec: Exec) -> Invocation {
        let mut inv = invocation(&self.config, &self.skill, &self.skill_dir, exec);
        inv.cancel = Some(std::sync::Arc::clone(&self.cancelled));
        inv
    }

    /// `/name args`.
    pub fn invocation_text(&self) -> String {
        if self.config.args.trim().is_empty() {
            format!("/{}", self.name)
        } else {
            format!("/{} {}", self.name, self.config.args)
        }
    }

    // ----- Breakpoints and control (called from the adapter's thread) -----

    /// Replace the breakpoints (1-based lines in SKILL.md).
    pub fn set_breakpoints(&self, lines: &[u32]) -> Vec<Breakpoint> {
        let report = verify_breakpoints(&self.steps, lines);
        *self.breakpoints.lock().unwrap_or_else(|e| e.into_inner()) = report
            .iter()
            .filter_map(|b| Some((b.id?, b.line?)))
            .collect();
        report
    }

    /// Resume a stopped run. Returns false if it wasn't stopped.
    pub fn resume(&self, tx: &Sender<Resume>, how: Resume) -> bool {
        {
            let mut st = self.lock();
            if !st.paused {
                return false;
            }
            st.paused = false;
        }
        tx.send(how).is_ok()
    }

    /// Stop at the next step.
    pub fn request_pause(&self) {
        self.pause.store(true, Ordering::SeqCst);
    }

    /// Run no more commands and end the run. A command already running is
    /// killed, with everything it started.
    pub fn cancel(&self, tx: Option<&Sender<Resume>>) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Some(tx) = tx {
            self.resume(tx, Resume::Disconnect);
        }
    }

    /// Send `terminated` unless it was already sent.
    pub fn terminate_once(&self, out: &Outbox) {
        if !self.terminated.swap(true, Ordering::SeqCst) {
            out.event(Event::terminated());
        }
    }

    pub fn is_finished(&self) -> bool {
        self.lock().finished
    }

    /// Start the run on its own thread; send it [`Resume`]s to go on from
    /// each stop.
    pub fn start(self: &Arc<Self>, out: Outbox) -> Sender<Resume> {
        let (tx, rx) = mpsc::channel();
        let me = Arc::clone(self);
        let spawned = std::thread::Builder::new()
            .name("skill".into())
            .spawn(move || me.run(&out, rx));
        if let Err(e) = spawned {
            tracing::error!("couldn't start the skill thread: {e}");
        }
        tx
    }

    // ----- The run (on its own thread) -----

    fn run(&self, out: &Outbox, rx: Receiver<Resume>) {
        self.lock().started = true;
        self.log_header(out);
        // Core aborts before any command when the shell is missing.
        if let Err(e) = exec::pick_shell(self.skill.frontmatter.str("shell").as_deref()) {
            self.lock().aborted = Some(format!("Skill requires bash: {e}"));
        }
        let mut debugger = Debugger {
            session: self,
            ctl: Control {
                out,
                rx,
                mode: if self.config.stop_on_entry {
                    Mode::Entry
                } else {
                    Mode::Run
                },
                prev_line: None,
            },
            next: 0,
            done: 0,
            visited: None,
        };
        // The listing and the arguments come before any command.
        while debugger.next < self.steps.len()
            && matches!(
                self.steps[debugger.next].phase,
                Phase::Listing | Phase::Arguments
            )
        {
            self.visit(debugger.next, &mut debugger.ctl);
            debugger.next += 1;
        }

        let exec = if self.config.exec {
            Exec::Run {
                timeout: self.config.timeout,
            }
        } else {
            Exec::DryRun
        };
        let rendered = render::render_with(&self.skill, &self.invocation(exec), &mut debugger);

        // Placeholders after the last command, then the output.
        let last = self.steps.len() - 1;
        while debugger.next < last {
            if !self.halted() {
                self.visit(debugger.next, &mut debugger.ctl);
            }
            debugger.next += 1;
        }
        {
            let mut st = self.lock();
            st.aborted = rendered.aborted.clone();
            st.rendered = Some(rendered.clone());
        }
        if !self.cancelled() {
            self.visit(last, &mut debugger.ctl);
        }
        if !self.cancelled() {
            self.log_final(out, &rendered);
            out.event(Event::exited(i32::from(rendered.aborted.is_some())));
        }
        {
            let mut st = self.lock();
            st.finished = true;
            st.paused = false;
        }
        self.terminate_once(out);
    }

    /// Reach step `i`: log it, and stop if asked to.
    fn visit(&self, i: usize, ctl: &mut Control) {
        let step = &self.steps[i];
        self.log_step(ctl.out, step);
        {
            let mut st = self.lock();
            st.step = Some(i);
        }
        if self.cancelled() {
            return;
        }
        let hits: Vec<i64> = self
            .breakpoints
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|(_, line)| step.covers(*line))
            .map(|(id, _)| *id)
            .collect();
        // A line is one statement: a breakpoint on it stops once.
        let new_line = ctl.prev_line != Some(step.line);
        ctl.prev_line = Some(step.line);
        let reason = if self.pause.swap(false, Ordering::SeqCst) {
            Some("pause")
        } else if !hits.is_empty() && new_line {
            Some("breakpoint")
        } else {
            match ctl.mode {
                Mode::Entry => Some("entry"),
                Mode::StepIn => Some("step"),
                Mode::Next { line }
                    if step.line != line || !matches!(step.phase, Phase::Substitution(_)) =>
                {
                    Some("step")
                }
                Mode::StepOut if step.phase == Phase::Output => Some("step"),
                _ => None,
            }
        };
        let Some(reason) = reason else {
            return;
        };
        let description = match (&step.phase, reason) {
            (Phase::Command(_), "breakpoint") => {
                format!("Breakpoint: before running {}", step.name)
            }
            (Phase::Command(_), _) => format!("Before running {}", step.name),
            (_, "breakpoint") => format!("Breakpoint at line {}: {}", step.line, step.name),
            _ => step.name.clone(),
        };
        {
            let mut st = self.lock();
            st.paused = true;
            st.reason = Some(reason.to_string());
        }
        let hits = if reason == "breakpoint" {
            hits
        } else {
            Vec::new()
        };
        ctl.out
            .event(Event::stopped_at(reason, &description, &hits));
        let how = ctl.rx.recv().unwrap_or(Resume::Disconnect);
        self.lock().paused = false;
        ctl.mode = match how {
            Resume::Continue => Mode::Run,
            Resume::Next => Mode::Next { line: step.line },
            Resume::StepIn => Mode::StepIn,
            Resume::StepOut => Mode::StepOut,
            Resume::Disconnect => {
                self.cancelled.store(true, Ordering::SeqCst);
                Mode::Run
            }
        };
    }

    /// Record a command's result (from core) as the run reaches it.
    fn record(&self, ran: Ran) {
        let mut st = self.lock();
        if ran.fails() && st.aborted.is_none() {
            st.aborted = Some(format!("line {}: {}", ran.run.line, ran.summary()));
        }
        st.results.push(ran);
    }

    // ----- Debug Console -----

    fn log_header(&self, out: &Outbox) {
        let mut s = format!("Debugging {}\n", self.invocation_text());
        s += &format!("  skill    {}\n", self.config.skill_md.display());
        s += &format!(
            "  project  {}  (commands run here)\n",
            self.config.project_dir.display()
        );
        s += &format!(
            "  commands {}\n",
            match (self.skill.commands.len(), self.config.exec) {
                (0, _) => "none".to_string(),
                (n, true) => format!(
                    "{n}, run for real (timeout {} s each; a running command can't be stopped early)",
                    self.config.timeout.as_secs_f64()
                ),
                (n, false) => format!("{n}, dry run: not run (launch with \"exec\": true)"),
            }
        );
        s += &format!(
            "  mode     {}\n",
            if self.config.auto_mode {
                "auto mode: commands that aren't allowed still run (deny and ask rules abort)"
            } else {
                "not auto mode: a command that isn't allowed aborts the skill (launch with \"autoMode\": true to simulate it)"
            }
        );
        if !self.config.rules.sources.is_empty() {
            s += &format!("  rules    {}\n", self.config.rules.sources.join(", "));
        }
        let serious: Vec<&Diagnostic> = self
            .diagnostics
            .iter()
            .filter(|d| d.severity != check::Severity::Info)
            .collect();
        if !serious.is_empty() {
            s += &format!(
                "  {} problem{} (see the Diagnostics scope):\n",
                serious.len(),
                if serious.len() == 1 { "" } else { "s" }
            );
            for d in serious {
                s += &format!(
                    "    line {} {} [{}] {}\n",
                    d.span.line + 1,
                    d.severity.label(),
                    d.code,
                    d.message
                );
            }
        }
        out.console("console", &s);
    }

    fn log_step(&self, out: &Outbox, step: &Step) {
        let text = match &step.phase {
            Phase::Listing => {
                let l = &self.dry.listing;
                if l.hidden {
                    format!(
                        "\nListing: hidden (disable-model-invocation: true): only you can run it\n  {}\n",
                        l.text
                    )
                } else {
                    format!(
                        "\nListing: the line the agent always sees (~{} tokens{})\n  {}\n",
                        l.tokens,
                        if l.truncated { ", truncated" } else { "" },
                        l.text
                    )
                }
            }
            Phase::Arguments => {
                let mut s = format!("\nArguments: {}\n", self.invocation_text());
                for v in self.arguments() {
                    s += &format!("  {} = {}\n", v.name, v.value);
                }
                s += "\nBody\n";
                s
            }
            Phase::Substitution(_) => format!("  line {:<3} {}\n", step.line, step.name),
            Phase::Command(_) => format!("  line {:<3} {}\n", step.line, step.name),
            Phase::Output => String::new(),
        };
        if !text.is_empty() {
            out.console("console", &text);
        }
    }

    fn log_result(&self, out: &Outbox, ran: &Ran) {
        out.console("console", &format!("           {}\n", ran.summary()));
        if !ran.run.output.trim().is_empty() {
            let mut text: String = ran
                .run
                .output
                .trim_end()
                .lines()
                .map(|l| format!("           │ {l}\n"))
                .collect();
            if ran.run.truncated {
                text += "           │ … (cut at 1 MiB)\n";
            }
            // stdout and stderr together, as the model reads them.
            out.console("stdout", &text);
        }
    }

    fn log_final(&self, out: &Outbox, rendered: &Rendered) {
        let tokens = spec::tokens(&rendered.output);
        let title = if rendered.aborted.is_some() {
            "What the model would have read"
        } else {
            "What the model reads"
        };
        out.console(
            "console",
            &format!(
                "\n──── {title} (~{tokens} tokens) ────\n{}\n────\n",
                rendered.output.trim_end()
            ),
        );
        let linked: Vec<&str> = rendered
            .resources
            .iter()
            .filter(|r| r.linked)
            .map(|r| r.path.as_str())
            .collect();
        if !linked.is_empty() {
            out.console(
                "console",
                &format!(
                    "Not included: {} (the model opens linked files only if it decides to)\n",
                    linked.join(", ")
                ),
            );
        }
        if let Some(why) = &rendered.aborted {
            out.console(
                "stderr",
                &format!(
                    "\nSkill aborted: {why}\nThe agent shows this error and the model never reads the text above.\n"
                ),
            );
        }
    }

    // ----- Stack, scopes, variables, evaluate -----

    pub fn source(&self) -> Source {
        Source {
            name: self
                .config
                .skill_md
                .file_name()
                .map(|n| n.to_string_lossy().into_owned()),
            path: Some(self.config.skill_md.display().to_string()),
        }
    }

    pub fn stack_frames(&self) -> Vec<StackFrame> {
        let Some(i) = self.lock().step else {
            return Vec::new();
        };
        let step = &self.steps[i];
        vec![StackFrame {
            id: 1,
            name: step.name.clone(),
            source: Some(self.source()),
            line: step.line,
            column: 1,
        }]
    }

    pub fn scopes(&self) -> Vec<Scope> {
        [
            ("Arguments", scope::ARGUMENTS),
            ("Placeholders", scope::PLACEHOLDERS),
            ("Variables", scope::VARIABLES),
            ("Command", scope::COMMAND),
            ("Results so far", scope::RESULTS),
            ("Listing", scope::LISTING),
            ("Diagnostics", scope::DIAGNOSTICS),
            ("Output", scope::OUTPUT),
        ]
        .into_iter()
        .map(|(name, r)| Scope {
            name: name.into(),
            variables_reference: r,
            expensive: false,
        })
        .collect()
    }

    pub fn variables(&self, reference: i64) -> Vec<Variable> {
        match reference {
            scope::ARGUMENTS => self.arguments(),
            scope::PLACEHOLDERS => {
                if self.dry.replacements.is_empty() {
                    return vec![var("(none)", "the body has no placeholders", "")];
                }
                self.dry
                    .replacements
                    .iter()
                    .map(|r| {
                        let mut ty = if r.received {
                            "received".to_string()
                        } else {
                            "not received: stays as written".to_string()
                        };
                        if r.in_command {
                            ty += ", in a command";
                        }
                        var(format!("line {}: {}", r.line, r.text), quote(&r.value), &ty)
                    })
                    .collect()
            }
            scope::VARIABLES => SKILL_VARIABLES
                .iter()
                .map(|v| {
                    let name = format!("${{{v}}}");
                    let value = self.expand(&name).unwrap_or_default();
                    var(name, quote(&value), "string")
                })
                .collect(),
            scope::COMMAND => self.command_variables(),
            scope::RESULTS => {
                let st = self.lock();
                if st.results.is_empty() {
                    return vec![var("(none yet)", "no command has been reached", "")];
                }
                st.results
                    .iter()
                    .enumerate()
                    .map(|(i, r)| Variable {
                        name: format!(
                            "line {}: {}",
                            r.run.line,
                            clip(first_line(&r.run.command), 50)
                        ),
                        value: r.summary(),
                        type_name: Some("command".into()),
                        variables_reference: scope::RESULT + i as i64,
                    })
                    .collect()
            }
            scope::LISTING => {
                let l = &self.dry.listing;
                vec![
                    var("text", quote(&l.text), "string"),
                    var("tokens", l.tokens.to_string(), "number"),
                    var("chars", l.chars.to_string(), "number"),
                    var("truncated", l.truncated.to_string(), "boolean"),
                    var("hidden", l.hidden.to_string(), "boolean"),
                ]
            }
            scope::DIAGNOSTICS => {
                if self.diagnostics.is_empty() {
                    return vec![var("(none)", "no problems found", "")];
                }
                self.diagnostics
                    .iter()
                    .map(|d| {
                        let mut value = d.message.clone();
                        if let Some(help) = &d.help {
                            value += &format!(" (help: {})", help.replace('\n', " "));
                        }
                        if let Some(fix) = &d.fix {
                            value += &format!(" (quick fix in the editor: {})", fix.title);
                        }
                        var(
                            format!(
                                "line {} {} [{}]",
                                d.span.line + 1,
                                d.severity.label(),
                                d.code
                            ),
                            value,
                            d.severity.label(),
                        )
                    })
                    .collect()
            }
            scope::OUTPUT => {
                let text = self.output();
                let st = self.lock();
                vec![
                    var("text", quote(&text), "string"),
                    var("tokens", spec::tokens(&text).to_string(), "number"),
                    var(
                        "state",
                        if st.rendered.is_some() {
                            "final"
                        } else {
                            "so far: commands not reached yet show [[not run: ...]]"
                        },
                        "",
                    ),
                    var(
                        "aborted",
                        st.aborted
                            .as_deref()
                            .map(quote)
                            .unwrap_or_else(|| "no".into()),
                        "",
                    ),
                ]
            }
            r if r >= scope::RESULT => {
                let st = self.lock();
                let Some(ran) = st.results.get((r - scope::RESULT) as usize) else {
                    return Vec::new();
                };
                let c = &ran.run;
                let mut v = vec![
                    var("command", quote(&c.command), "string"),
                    var("line", c.line.to_string(), "number"),
                    var("permission", verdict_text(&c.permission), ""),
                ];
                match &c.status {
                    CommandStatus::Ran { exit, ms } => {
                        v.push(var("exit", exit.to_string(), "number"));
                        v.push(var("ms", ms.to_string(), "number"));
                    }
                    CommandStatus::TimedOut { ms } => {
                        v.push(var("timed out after ms", ms.to_string(), "number"))
                    }
                    CommandStatus::Failed { error } => v.push(var("error", quote(error), "string")),
                    CommandStatus::NotRun => v.push(var(
                        "not run",
                        quote(ran.skipped.as_deref().unwrap_or("")),
                        "string",
                    )),
                }
                v.push(var("output", quote(&c.output), "stdout and stderr"));
                if c.truncated {
                    v.push(var("truncated", "true: cut at 1 MiB", "boolean"));
                }
                v.push(var("aborts the skill", c.aborts.to_string(), "boolean"));
                v
            }
            _ => Vec::new(),
        }
    }

    fn arguments(&self) -> Vec<Variable> {
        let positional = &self.dry.positional;
        let named = self.skill.frontmatter.list("arguments");
        let used = self
            .skill
            .substitutions
            .iter()
            .filter(|s| !s.escaped)
            .filter_map(|s| match s.kind {
                SubstKind::Index(n) | SubstKind::Positional(n) => Some(n + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let count = used.max(named.len()).max(positional.len()).min(20);
        let mut v = vec![var("$ARGUMENTS", quote(&self.config.args), "string")];
        for i in 0..count {
            let (value, ty) = match (positional.get(i), named.get(i)) {
                (Some(p), Some(n)) => (quote(p), format!("${n}")),
                (Some(p), None) => (quote(p), "string".into()),
                (None, _) => (
                    format!("(no argument: `${i}` stays as written)"),
                    "not received".into(),
                ),
            };
            v.push(var(format!("${i}"), value, &ty));
        }
        for (i, n) in named.iter().enumerate() {
            let (value, ty) = match positional.get(i) {
                Some(p) => (quote(p), format!("named, ${i}")),
                None => (quote(""), format!("named, ${i}: empty when missing")),
            };
            v.push(var(format!("${n}"), value, &ty));
        }
        if let Some(hint) = self.skill.frontmatter.argument_hint() {
            v.push(var("argument-hint", quote(&hint), "string"));
        }
        if self.dry.appended_arguments {
            v.push(var(
                "appended",
                quote(&format!("ARGUMENTS: {}", self.config.args)),
                "no placeholder received an argument, so the agent appends them",
            ));
        }
        v
    }

    /// The command at the current stop, or the next one to run.
    fn current_command(&self) -> Option<(usize, bool)> {
        let st = self.lock();
        if let Some(Phase::Command(k)) = st.step.map(|i| &self.steps[i].phase) {
            // At a command: it's the one about to run, unless it already has.
            if st.results.len() <= *k {
                return Some((*k, true));
            }
        }
        let k = st.results.len();
        (k < self.dry.commands.len() && !st.finished).then_some((k, false))
    }

    fn command_variables(&self) -> Vec<Variable> {
        let Some((k, here)) = self.current_command() else {
            return vec![var("(none)", "no command left to run", "")];
        };
        let c = &self.dry.commands[k];
        let aborted = self.lock().aborted.is_some();
        let auto = self.config.auto_mode;
        let permission = match (&c.permission, c.permission.aborts(auto)) {
            (Verdict::Allowed, _) => "allowed".to_string(),
            (v, true) => format!("{}: the agent aborts the skill", verdict_text(v)),
            (v, false) => format!("{}: runs anyway in auto mode", verdict_text(v)),
        };
        let will_run = if aborted {
            "no: the skill was already aborted".to_string()
        } else if self.cancelled() {
            "no: debugging stopped".to_string()
        } else if c.permission.aborts(auto) {
            let tip = if matches!(c.permission, Verdict::NotAllowed { .. }) {
                " (launch with \"autoMode\": true to simulate auto mode)"
            } else {
                ""
            };
            format!("no: the permission check fails, so the agent aborts the skill{tip}")
        } else if self.config.exec {
            format!("yes (timeout {} s)", self.config.timeout.as_secs_f64())
        } else {
            "no: dry run (launch with \"exec\": true)".to_string()
        };
        let mut v = vec![
            var("state", if here { "about to run" } else { "next" }, ""),
            var("command", quote(&c.command), "string"),
            var(
                "as written",
                quote(&self.skill.commands[k].command),
                "string",
            ),
            var("line", c.line.to_string(), "number"),
            var(
                "cwd",
                quote(&render::slash(&self.config.project_dir)),
                "string",
            ),
            var("permission", permission, ""),
            var("will run", will_run, ""),
        ];
        let step = self.steps.iter().find(|s| s.phase == Phase::Command(k));
        for r in &self.dry.replacements {
            if r.in_command && step.is_some_and(|s| s.covers(r.line)) {
                v.push(var(
                    format!("  {}", r.text),
                    quote(&r.value),
                    if r.received {
                        "received, pasted into the command"
                    } else {
                        "not received: stays as written in the command"
                    },
                ));
            }
        }
        v
    }

    /// Evaluate `expression` in the Debug Console or on hover: a
    /// placeholder (`$0`, `$ARGUMENTS`, `${CLAUDE_SKILL_DIR}`, or any text
    /// containing them), or `output`, `listing`, `command`, `permission`,
    /// `aborted`.
    pub fn evaluate(&self, expression: &str) -> Option<String> {
        let e = expression.trim();
        match e {
            "output" => return Some(self.output()),
            "listing" => return Some(self.dry.listing.text.clone()),
            "command" => {
                return self
                    .current_command()
                    .map(|(k, _)| self.dry.commands[k].command.clone())
            }
            "permission" => {
                return self
                    .current_command()
                    .map(|(k, _)| verdict_text(&self.dry.commands[k].permission))
            }
            "aborted" => return Some(self.lock().aborted.clone().unwrap_or_else(|| "no".into())),
            "args" | "arguments" => return Some(self.config.args.clone()),
            _ => {}
        }
        let named = self.skill.frontmatter.list("arguments");
        let bare = if e == "ARGUMENTS" || e.starts_with("ARGUMENTS[") {
            Some(format!("${e}"))
        } else if e.starts_with("CLAUDE_") {
            Some(format!("${{{e}}}"))
        } else if (!e.is_empty() && e.chars().all(|c| c.is_ascii_digit()))
            || named.iter().any(|n| n == e)
        {
            Some(format!("${e}"))
        } else {
            None
        };
        self.expand(bare.as_deref().unwrap_or(e))
    }

    /// Fill in the placeholders of `text` the way the agent would for this
    /// run, using `skillsdbg-core`. `None` if `text` has none.
    pub fn expand(&self, text: &str) -> Option<String> {
        if let Some(hit) = self
            .expanded
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(text)
        {
            return hit.clone();
        }
        let frontmatter: String = self
            .skill
            .source
            .lines()
            .take(self.skill.body_line as usize)
            .map(|l| format!("{l}\n"))
            .collect();
        let skill = parse::parse(&format!("{frontmatter}{text}"));
        let value = (!skill.substitutions.is_empty()).then(|| {
            let r = render::render(&skill, &self.invocation(Exec::DryRun));
            let mut out = r.output;
            if r.appended_arguments {
                if let Some(at) = out.rfind("\n\nARGUMENTS: ") {
                    out.truncate(at);
                }
            }
            out
        });
        self.expanded
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(text.to_string(), value.clone());
        value
    }
}

fn invocation(config: &SkillConfig, skill: &Skill, skill_dir: &Path, exec: Exec) -> Invocation {
    Invocation {
        args: config.args.clone(),
        session_id: config.session_id.clone(),
        skill_dir: skill_dir.to_path_buf(),
        project_dir: config.project_dir.clone(),
        effort: skill.frontmatter.str("effort"),
        exec,
        rules: config.rules.clone(),
        auto_mode: config.auto_mode,
        cancel: None,
    }
}

struct Control<'a> {
    out: &'a Outbox,
    rx: Receiver<Resume>,
    mode: Mode,
    /// The line of the step before, so a breakpoint stops once per line.
    prev_line: Option<u32>,
}

/// The debugger in core's render loop.
struct Debugger<'a> {
    session: &'a SkillSession,
    ctl: Control<'a>,
    /// The next step to visit.
    next: usize,
    /// Commands `after` has seen.
    done: usize,
    /// The last command `before` stopped at.
    visited: Option<usize>,
}

impl Debugger<'_> {
    /// Go through the steps up to and including command `index`'s, unless
    /// the run has stopped going through steps.
    fn reach(&mut self, index: usize) {
        let s = self.session;
        let at = s
            .steps
            .iter()
            .position(|st| st.phase == Phase::Command(index))
            .unwrap_or(self.next);
        while self.next <= at {
            if !s.halted() {
                s.visit(self.next, &mut self.ctl);
            }
            self.next += 1;
        }
    }
}

impl Hooks for Debugger<'_> {
    /// Before core runs a command: stop at it if asked, then run it unless
    /// debugging was stopped.
    fn before(&mut self, cmd: &PendingCommand) -> bool {
        self.reach(cmd.index);
        self.visited = Some(cmd.index);
        !self.session.cancelled()
    }

    /// After core ran (or skipped) a command: record and stream the result.
    /// In a dry run, or when the permission check or an earlier failure
    /// stops it, `before` isn't called, so the stop happens here.
    fn after(&mut self, run: &CommandRun) {
        let index = self.done;
        self.done += 1;
        if self.visited != Some(index) {
            self.reach(index);
        }
        let s = self.session;
        let cancelled = s.cancelled();
        let earlier = s.lock().aborted.is_some();
        let skipped = matches!(run.status, CommandStatus::NotRun).then(|| {
            if run.aborts {
                verdict_text(&run.permission)
            } else if cancelled {
                "debugging stopped".into()
            } else if earlier {
                "the agent already aborted the skill".into()
            } else if !s.config.exec {
                "dry run (launch with \"exec\": true to run commands)".into()
            } else {
                "skipped".into()
            }
        });
        let ran = Ran {
            index,
            run: run.clone(),
            skipped,
        };
        if !cancelled {
            s.log_result(self.ctl.out, &ran);
        }
        s.record(ran);
    }
}

fn var(name: impl Into<String>, value: impl Into<String>, ty: &str) -> Variable {
    Variable {
        name: name.into(),
        value: value.into(),
        type_name: (!ty.is_empty()).then(|| ty.to_string()),
        variables_reference: 0,
    }
}

/// A string as a JSON literal: quoted, with newlines escaped.
fn quote(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
}

fn first_line(s: &str) -> &str {
    s.lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        s.chars().take(max.saturating_sub(1)).collect::<String>() + "…"
    }
}

/// Whether `path` is a SKILL.md (by name).
pub fn is_skill_file(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("SKILL.md"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::io::Write;
    use std::sync::mpsc::Receiver;

    /// Collects the adapter's messages and passes them on, one at a time.
    struct Frames {
        buf: Vec<u8>,
        tx: Sender<Value>,
    }

    impl Write for Frames {
        fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
            self.buf.extend_from_slice(data);
            Ok(data.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            while let Some(end) = self.buf.windows(4).position(|w| w == b"\r\n\r\n") {
                let header = String::from_utf8_lossy(&self.buf[..end]).to_string();
                let len: usize = header
                    .trim_start_matches("Content-Length:")
                    .trim()
                    .parse()
                    .unwrap();
                if self.buf.len() < end + 4 + len {
                    break;
                }
                let body: Vec<u8> = self.buf.drain(..end + 4 + len).skip(end + 4).collect();
                let _ = self.tx.send(serde_json::from_slice(&body).unwrap());
            }
            Ok(())
        }
    }

    struct Run {
        session: Arc<SkillSession>,
        tx: Sender<Resume>,
        rx: Receiver<Value>,
        /// Debug Console text so far, as (category, text).
        console: Vec<(String, String)>,
    }

    impl Run {
        /// Wait for event `name`, keeping the console output on the way.
        fn wait(&mut self, name: &str) -> Value {
            loop {
                let m = self
                    .rx
                    .recv_timeout(Duration::from_secs(20))
                    .unwrap_or_else(|_| panic!("no `{name}` event"));
                if m["event"] == "output" {
                    self.console.push((
                        m["body"]["category"].as_str().unwrap().into(),
                        m["body"]["output"].as_str().unwrap().into(),
                    ));
                }
                if m["event"] == name {
                    return m;
                }
            }
        }

        fn stopped_line(&mut self) -> (String, u32) {
            let e = self.wait("stopped");
            let frames = self.session.stack_frames();
            (
                e["body"]["reason"].as_str().unwrap().to_string(),
                frames[0].line,
            )
        }

        fn resume(&self, how: Resume) {
            assert!(self.session.resume(&self.tx, how), "not stopped");
        }

        fn var(&self, scope: i64, name: &str) -> String {
            self.session
                .variables(scope)
                .into_iter()
                .find(|v| v.name == name)
                .unwrap_or_else(|| panic!("no variable {name} in scope {scope}"))
                .value
        }

        fn console(&self, category: &str) -> String {
            self.console
                .iter()
                .filter(|(c, _)| c == category)
                .map(|(_, t)| t.as_str())
                .collect()
        }
    }

    const SKILL: &str = "---
name: greet
description: Greet someone. Use when testing.
argument-hint: [who]
arguments: [who]
allowed-tools: Bash(echo *) Bash(exit *)
---
Hello $who and $0.
!`echo hi $0 && echo warn >&2`
!`exit 3`
!`echo never > marker.txt`
Done.
";

    fn session(dir: &Path, exec: bool, stop_on_entry: bool) -> Arc<SkillSession> {
        session_of(dir, SKILL, "Ada", exec, stop_on_entry, false)
    }

    /// A session for `src` in `dir/greet`, run in `dir/project`, with no
    /// permission rules from settings (so the tests don't depend on yours).
    fn session_of(
        dir: &Path,
        src: &str,
        args: &str,
        exec: bool,
        stop_on_entry: bool,
        auto_mode: bool,
    ) -> Arc<SkillSession> {
        let skill = dir.join("greet");
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), src).unwrap();
        let project = dir.join("project");
        std::fs::create_dir_all(&project).unwrap();
        let launch = LaunchArguments {
            skill: Some(skill.display().to_string()),
            args: Some(Value::String(args.into())),
            exec: Some(exec),
            cwd: Some(project.display().to_string()),
            stop_on_entry,
            session_id: Some("sess-1".into()),
            auto_mode: Some(auto_mode),
            ..Default::default()
        };
        let mut config = SkillConfig::from_launch(&launch).unwrap();
        assert_eq!(config.timeout, exec::DEFAULT_TIMEOUT);
        config.rules = Rules::default();
        Arc::new(SkillSession::load(config).unwrap())
    }

    fn start(session: Arc<SkillSession>, breakpoints: &[u32]) -> Run {
        let report = session.set_breakpoints(breakpoints);
        assert!(report.iter().all(|b| b.verified), "{report:?}");
        let (tx, rx) = mpsc::channel();
        let out = Outbox::new(Box::new(Frames {
            buf: Vec::new(),
            tx,
        }));
        let resume = session.start(out);
        Run {
            session,
            tx: resume,
            rx,
            console: Vec::new(),
        }
    }

    #[test]
    fn steps_follow_the_file() {
        let s = parse::parse(SKILL);
        let got: Vec<(Phase, u32)> = steps(&s).into_iter().map(|s| (s.phase, s.line)).collect();
        assert_eq!(
            got,
            vec![
                (Phase::Listing, 3),
                (Phase::Arguments, 4),
                (Phase::Substitution(0), 8),
                (Phase::Substitution(1), 8),
                (Phase::Command(0), 9),
                (Phase::Command(1), 10),
                (Phase::Command(2), 11),
                (Phase::Output, 12),
            ]
        );
        let bps = verify_breakpoints(&steps(&s), &[9, 7, 12]);
        assert!(bps[0].verified);
        assert!(!bps[1].verified, "the closing --- runs nothing");
        assert!(bps[2].verified);
    }

    #[cfg(unix)]
    #[test]
    fn breakpoints_stop_before_commands_and_report_the_abort() {
        let t = tempfile::tempdir().unwrap();
        let mut run = start(session(t.path(), true, false), &[9, 10]);

        // Stopped before `echo hi $0`.
        assert_eq!(run.stopped_line(), ("breakpoint".into(), 9));
        assert_eq!(
            run.var(scope::COMMAND, "command"),
            "\"echo hi Ada && echo warn >&2\""
        );
        assert_eq!(
            run.var(scope::COMMAND, "as written"),
            "\"echo hi $0 && echo warn >&2\""
        );
        assert_eq!(run.var(scope::COMMAND, "state"), "about to run");
        assert_eq!(run.var(scope::COMMAND, "permission"), "allowed");
        assert!(run
            .var(scope::COMMAND, "will run")
            .starts_with("yes (timeout 120 s)"));
        assert_eq!(run.var(scope::COMMAND, "  $0"), "\"Ada\"");
        let placeholders = run.session.variables(scope::PLACEHOLDERS);
        let who = placeholders
            .iter()
            .find(|v| v.name == "line 8: $who")
            .unwrap();
        assert_eq!(who.value, "\"Ada\"");
        assert_eq!(who.type_name.as_deref(), Some("received"));
        assert_eq!(run.var(scope::ARGUMENTS, "$ARGUMENTS"), "\"Ada\"");
        assert_eq!(run.var(scope::ARGUMENTS, "$0"), "\"Ada\"");
        assert_eq!(run.var(scope::ARGUMENTS, "$who"), "\"Ada\"");
        assert_eq!(
            run.var(scope::VARIABLES, "${CLAUDE_SESSION_ID}"),
            "\"sess-1\""
        );
        let project = render::slash(&t.path().join("project").canonicalize().unwrap());
        assert_eq!(
            run.var(scope::VARIABLES, "${CLAUDE_PROJECT_DIR}"),
            quote(&project)
        );
        assert!(run
            .var(scope::LISTING, "text")
            .contains("- greet: Greet someone."));
        assert!(run.session.variables(scope::RESULTS)[0]
            .name
            .contains("none"));
        assert!(
            run.console("console").contains("line 8   $who → \"Ada\""),
            "{:?}",
            run.console
        );
        run.resume(Resume::Continue);

        // Stopped before `exit 3`, with the first result in.
        assert_eq!(run.stopped_line(), ("breakpoint".into(), 10));
        let results = run.session.variables(scope::RESULTS);
        assert_eq!(results.len(), 1);
        assert!(
            results[0].value.starts_with("✓ exit 0"),
            "{}",
            results[0].value
        );
        // stdout and stderr together, as the model reads them.
        let detail = run.session.variables(results[0].variables_reference);
        let value = |name: &str| {
            detail
                .iter()
                .find(|v| v.name == name)
                .unwrap()
                .value
                .clone()
        };
        assert_eq!(value("output"), "\"hi Ada\\nwarn\\n\"");
        assert_eq!(value("permission"), "allowed");
        assert_eq!(value("aborts the skill"), "false");
        let so_far = run.session.evaluate("output").unwrap();
        assert!(
            so_far.starts_with("Hello Ada and Ada.\nhi Ada\nwarn\n[[not run: exit 3]]"),
            "{so_far}"
        );
        assert_eq!(run.var(scope::COMMAND, "command"), "\"exit 3\"");
        assert!(run
            .console("stdout")
            .contains("│ hi Ada\n           │ warn"));
        run.resume(Resume::Continue);

        // `exit 3` aborts the skill: the last command never runs.
        run.wait("terminated");
        let aborted = run.session.with_state(|s| s.aborted.clone()).unwrap();
        assert!(aborted.contains("Shell command failed"), "{aborted}");
        assert!(aborted.contains("exit 3"), "{aborted}");
        assert!(run
            .console("stderr")
            .contains("Skill aborted: Shell command failed"));
        assert!(run
            .console("console")
            .contains("What the model would have read"));
        assert!(!t.path().join("project/marker.txt").exists());
        run.session.with_state(|s| {
            assert_eq!(s.results.len(), 3);
            assert!(s.results[1].fails());
            assert!(s.results[2]
                .skipped
                .as_deref()
                .unwrap()
                .contains("already aborted"));
            // The final text is core's.
            let r = s.rendered.as_ref().unwrap();
            assert!(r.output.contains("hi Ada\nwarn"));
            assert!(matches!(
                r.commands[0].status,
                CommandStatus::Ran { exit: 0, .. }
            ));
            assert!(s.finished);
        });
        let fin = run
            .session
            .with_state(|s| s.rendered.as_ref().unwrap().output.clone());
        assert_eq!(run.session.output(), fin);
    }

    #[test]
    fn steps_through_a_dry_run() {
        let t = tempfile::tempdir().unwrap();
        let mut run = start(session(t.path(), false, true), &[]);
        assert_eq!(run.stopped_line(), ("entry".into(), 3));
        run.resume(Resume::Next);
        assert_eq!(run.stopped_line(), ("step".into(), 4));
        run.resume(Resume::Next);
        assert_eq!(run.stopped_line(), ("step".into(), 8));
        // `next` treats the line as one statement; `stepIn` doesn't.
        run.resume(Resume::StepIn);
        assert_eq!(run.stopped_line(), ("step".into(), 8));
        run.resume(Resume::Next);
        assert_eq!(run.stopped_line(), ("step".into(), 9));
        assert!(run
            .var(scope::COMMAND, "will run")
            .starts_with("no: dry run"));
        run.resume(Resume::StepOut);
        assert_eq!(run.stopped_line(), ("step".into(), 12));
        let out = run.session.evaluate("output").unwrap();
        assert!(
            out.contains("[[not run: echo hi Ada && echo warn >&2]]"),
            "{out}"
        );
        assert_eq!(run.var(scope::OUTPUT, "state"), "final");
        assert_eq!(run.var(scope::OUTPUT, "aborted"), "no");
        run.resume(Resume::Continue);
        run.wait("terminated");
        assert!(run.session.with_state(|s| s.aborted.is_none()));
        assert!(run.console("console").contains("What the model reads"));
        assert!(!t.path().join("project/marker.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn disconnect_runs_nothing_more() {
        let t = tempfile::tempdir().unwrap();
        let mut run = start(session(t.path(), true, false), &[9]);
        assert_eq!(run.stopped_line().1, 9);
        run.session.cancel(Some(&run.tx));
        run.wait("terminated");
        run.session.with_state(|s| {
            assert!(s
                .results
                .iter()
                .all(|r| r.skipped.as_deref() == Some("debugging stopped")));
        });
    }

    #[cfg(unix)]
    #[test]
    fn stopping_mid_command_kills_it_and_runs_nothing_more() {
        let src = "---\nname: greet\ndescription: d\nallowed-tools: Bash(sleep *) Bash(touch *)\n---\n!`sleep 5`\n!`touch marker.txt`\n";
        let t = tempfile::tempdir().unwrap();
        let mut run = start(session_of(t.path(), src, "", true, false, false), &[]);
        std::thread::sleep(Duration::from_millis(300));
        // `sleep 5` is running: Stop kills it, and nothing after it runs.
        let stopped = std::time::Instant::now();
        run.session.cancel(None);
        run.wait("terminated");
        assert!(
            stopped.elapsed() < Duration::from_secs(3),
            "killed, not waited for"
        );
        run.session.with_state(|s| {
            assert!(!matches!(
                s.results[0].run.status,
                CommandStatus::Ran { exit: 0, .. }
            ));
            assert_eq!(s.results[1].skipped.as_deref(), Some("debugging stopped"));
        });
        assert!(!t.path().join("project/marker.txt").exists());
    }

    #[test]
    fn evaluates_placeholders_like_the_agent() {
        let t = tempfile::tempdir().unwrap();
        let s = session(t.path(), false, false);
        assert_eq!(s.evaluate("$0").as_deref(), Some("Ada"));
        assert_eq!(s.evaluate("0").as_deref(), Some("Ada"));
        assert_eq!(s.evaluate("$ARGUMENTS").as_deref(), Some("Ada"));
        assert_eq!(s.evaluate("who").as_deref(), Some("Ada"));
        assert_eq!(s.evaluate("Hi $who!").as_deref(), Some("Hi Ada!"));
        assert_eq!(s.evaluate("CLAUDE_SESSION_ID").as_deref(), Some("sess-1"));
        let dir = render::slash(&t.path().join("greet").canonicalize().unwrap());
        assert_eq!(s.evaluate("${CLAUDE_SKILL_DIR}"), Some(dir));
        assert!(s
            .evaluate("output")
            .unwrap()
            .starts_with("Hello Ada and Ada."));
        assert_eq!(
            s.evaluate("command").as_deref(),
            Some("echo hi Ada && echo warn >&2")
        );
        assert_eq!(s.evaluate("nonsense"), None);
    }

    const CURL: &str = "---
name: greet
description: Fetch. Use when testing.
allowed-tools: Bash(echo *)
---
Fetch: !`curl https://example.invalid`
Done.
";

    #[test]
    fn a_command_that_isnt_allowed_aborts_outside_auto_mode() {
        let t = tempfile::tempdir().unwrap();
        let mut run = start(session_of(t.path(), CURL, "", false, false, false), &[6]);
        assert_eq!(run.stopped_line(), ("breakpoint".into(), 6));
        let permission = run.var(scope::COMMAND, "permission");
        assert!(
            permission.starts_with("not allowed: `curl https://example.invalid`"),
            "{permission}"
        );
        assert!(run
            .var(scope::COMMAND, "will run")
            .starts_with("no: the permission check fails"));
        assert_eq!(
            run.session.evaluate("permission").unwrap(),
            verdict_text(&run.session.dry.commands[0].permission)
        );
        run.resume(Resume::Continue);
        run.wait("terminated");
        let aborted = run.session.with_state(|s| s.aborted.clone()).unwrap();
        assert!(
            aborted.starts_with("Shell command permission check failed"),
            "{aborted}"
        );
        run.session.with_state(|s| {
            assert!(s.results[0].fails());
            assert!(s.results[0].summary().starts_with("✗ permission check"));
        });
        assert!(run.console("stderr").contains("permission check failed"));

        // Auto mode lets it through (here as a dry run).
        let t = tempfile::tempdir().unwrap();
        let mut run = start(session_of(t.path(), CURL, "", false, false, true), &[6]);
        run.stopped_line();
        assert!(run
            .var(scope::COMMAND, "permission")
            .ends_with("runs anyway in auto mode"));
        assert!(run
            .var(scope::COMMAND, "will run")
            .starts_with("no: dry run"));
        run.resume(Resume::Continue);
        run.wait("terminated");
        assert!(run.session.with_state(|s| s.aborted.is_none()));
    }

    #[test]
    fn missing_arguments_follow_the_substitution_rules() {
        let src = "---\nname: greet\ndescription: d\narguments: [env, region]\n---\nDeploy $0 to $1 in $region, \\$2 literal.\n";
        let t = tempfile::tempdir().unwrap();
        let s = session_of(t.path(), src, "prod", false, false, false);
        // A missing indexed argument stays as written; a named one is empty.
        assert_eq!(s.evaluate("$1").as_deref(), Some("$1"));
        assert_eq!(s.evaluate("region").as_deref(), Some(""));
        let args = s.variables(scope::ARGUMENTS);
        let arg = |n: &str| args.iter().find(|v| v.name == n).unwrap().clone();
        assert!(arg("$1").value.contains("stays as written"));
        assert_eq!(arg("$region").value, "\"\"");
        let placeholders = s.variables(scope::PLACEHOLDERS);
        let one = placeholders
            .iter()
            .find(|v| v.name == "line 6: $1")
            .unwrap();
        assert_eq!(one.value, "\"$1\"");
        assert_eq!(
            one.type_name.as_deref(),
            Some("not received: stays as written")
        );
        // `\$2` is text: no step, no placeholder.
        assert!(placeholders.iter().all(|v| !v.name.contains("$2")));
        let names: Vec<&str> = s.steps.iter().map(|s| s.name.as_str()).collect();
        assert!(
            names.contains(&"$1 stays as written (no argument)"),
            "{names:?}"
        );
        assert_eq!(
            s.steps.len(),
            6,
            "listing, arguments, three placeholders, output"
        );
        assert!(s.output().starts_with("Deploy prod to $1 in , $2 literal."));
    }

    #[test]
    fn launch_accepts_new_and_legacy_fields() {
        let new: LaunchArguments = serde_json::from_value(serde_json::json!({
            "type": "skillsdbg", "request": "launch", "name": "x", "__sessionId": "abc",
            "skill": "/s/SKILL.md", "args": "42 \"main branch\"", "exec": true,
            "program": "/s/SKILL.md", "skillArgs": "42 \"main branch\"", "noCommands": false,
            "templateOnly": true, "stopOnEntry": true
        }))
        .unwrap();
        assert_eq!(new.skill_path().as_deref(), Some("/s/SKILL.md"));
        assert_eq!(new.skill_arguments(), "42 \"main branch\"");
        assert!(new.exec_commands());
        assert!(new.stop_on_entry);

        let legacy: LaunchArguments = serde_json::from_value(serde_json::json!({
            "program": "/s/SKILL.md", "skillArgs": "7", "noCommands": true
        }))
        .unwrap();
        assert_eq!(legacy.skill_path().as_deref(), Some("/s/SKILL.md"));
        assert_eq!(legacy.skill_arguments(), "7");
        assert!(!legacy.exec_commands());

        let words: LaunchArguments =
            serde_json::from_value(serde_json::json!({ "skill": "x", "args": ["a", "b c"] }))
                .unwrap();
        assert_eq!(words.skill_arguments(), "a \"b c\"");
        assert!(!words.exec_commands(), "commands only run when asked");

        let template: LaunchArguments =
            serde_json::from_value(serde_json::json!({ "program": "/p/a.prompt.rtpl" })).unwrap();
        assert_eq!(template.skill_path(), None);
    }
}
