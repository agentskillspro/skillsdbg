//! skillsdbg: see exactly what your Agent Skill sends to the model, and fix
//! it before your users hit it.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand};

mod api;
mod auth;
mod commands;
mod discover;
mod fixes;
mod mcp;
mod prompt;
mod skills;
mod ui;

use commands::check::Format;
use commands::show::Target;

const COMMAND_GROUPS: &str = "\
See what the agent sees
  (none)    Every skill here: what it costs in context, what's broken, what to run next
  show      The exact text the model reads when a skill runs, placeholders filled in
  step      Walk through a run phase by phase, pausing before each command
  run       Send the rendered skill to a model (your own API key) and read the answer

Fix and keep it fixed
  check     Every problem with the line and the fix; --fix applies the safe ones; --format github for CI
  new       Create a skill that passes check from the first minute

In your editor and your agent
  lsp       Language server: diagnostics, hover, completion, go-to-file for SKILL.md
  dap       Debug adapter: breakpoints on a skill's phases and commands
  mcp       The same checks, previews and fixes as tools for Claude Code, Codex and other agents
  setup     Install skillsdbg's skill for agents and show the MCP setup

Optional AgentSkillsPro account
  share     Upload a run and get a link to send a teammate
  login     Connect an account (reuses a pruf or serum login if you have one)
  logout    Disconnect
  whoami    Show the connected account

Prompt templates
  prompt    Debug .prompt.rtpl templates: render, analyze, coverage, mutation testing
  config    Show the detected model provider";

#[derive(Parser)]
#[command(
    name = "skillsdbg",
    version,
    about = "See exactly what your Agent Skill sends to the model, and fix it before your users hit it.",
    before_help = COMMAND_GROUPS,
    after_help = "Run `skillsdbg` with no arguments to check every skill in this project and ~/.claude/skills.\nDocs: https://skillsdbg.agentskillspro.com/docs/",
    disable_help_subcommand = true
)]
struct Cli {
    /// Show debug logs on stderr
    #[arg(short, long, global = true)]
    verbose: bool,

    /// With no command: list every skill, including healthy personal ones
    #[arg(long)]
    all: bool,

    /// With no command: print the skill table as JSON
    #[arg(long)]
    json: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

/// Which skill, with which arguments.
#[derive(clap::Args, Clone)]
struct SkillArgs {
    /// Skill name (e.g. `deploy`), folder, or SKILL.md path. Defaults to ./SKILL.md
    /// or the only skill here.
    skill: Option<String>,

    /// Arguments, as you'd type them after /name. Put them after `--` if they start with `-`.
    args: Vec<String>,

    /// The argument string exactly as typed after /name (instead of separate words)
    #[arg(long = "args", value_name = "STRING", conflicts_with = "args")]
    raw_args: Option<String>,

    /// Run the skill's !`commands` for real, in the current directory
    #[arg(long)]
    exec: bool,

    /// Seconds each command may run with --exec (Claude Code's default is 120)
    #[arg(long, default_value_t = 120, value_name = "SECS")]
    timeout: u64,

    /// Simulate auto mode: commands no rule allows don't abort the skill
    #[arg(long)]
    auto_mode: bool,
}

impl SkillArgs {
    fn target(self) -> Target {
        Target {
            skill: self.skill,
            args: self.args,
            raw_args: self.raw_args,
            exec: self.exec,
            timeout: Duration::from_secs(self.timeout),
            auto_mode: self.auto_mode,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Every skill here: context cost, what's broken, what to run next (the default)
    #[command(hide = true)]
    Doctor {
        /// Check skills under this path instead of the project and ~/.claude/skills
        path: Option<PathBuf>,
        #[arg(long)]
        json: bool,
        /// Include healthy personal skills in the table
        #[arg(long)]
        all: bool,
    },

    /// The exact text the model reads when a skill runs
    #[command(
        after_help = "Examples:\n  skillsdbg show deploy prod\n  skillsdbg show ./skills/fix-issue 1234 --exec\n  skillsdbg show deploy --json > trace.json\n  skillsdbg show deploy prod | pbcopy     # piped: just the text"
    )]
    Show {
        #[command(flatten)]
        skill: SkillArgs,
        /// Print the full trace as JSON (skillsdbg.trace/v1)
        #[arg(long)]
        json: bool,
    },

    /// Walk through a run phase by phase, pausing before each command
    Step {
        #[command(flatten)]
        skill: SkillArgs,
        /// Print every phase without pausing
        #[arg(long)]
        no_pause: bool,
    },

    /// Send the rendered skill to a model and read the answer
    Run {
        #[command(flatten)]
        skill: SkillArgs,
        /// A user request to send before the skill, as when the model picks it itself
        #[arg(long, short)]
        prompt: Option<String>,
        /// Model to use (default: your provider's default)
        #[arg(long, short)]
        model: Option<String>,
        #[arg(long)]
        json: bool,
    },

    /// Every problem, with the line and the fix
    #[command(
        after_help = "Exit status: 1 if any skill has errors (or warnings, with --strict).\n\nIn GitHub Actions:\n  - run: npx -y @agentskillspro/skillsdbg check --format github"
    )]
    Check {
        /// Skill name, folder, SKILL.md, or a directory of skills (default: this project's skills)
        target: Option<String>,
        #[arg(long, short, value_enum, default_value = "text")]
        format: Format,
        /// Fail on warnings too
        #[arg(long)]
        strict: bool,
        /// Hide notes (info-level findings)
        #[arg(long, short)]
        quiet: bool,
        /// Explain a finding code, e.g. `skillsdbg check --explain broken-link`
        #[arg(long, value_name = "CODE")]
        explain: Option<String>,
        /// Apply the safe fixes (typo'd paths, YAML quoting and types, tool
        /// typos, relative script paths), then report what's left
        #[arg(long)]
        fix: bool,
        /// Apply every fix, including ones that change behaviour or permissions
        /// (pre-approving commands, escaping `$5`, renaming)
        #[arg(long, conflicts_with = "fix")]
        fix_all: bool,
    },

    /// Create a skill that passes check from the first minute
    New {
        /// Skill name (lowercase, hyphens)
        name: String,
        /// Create it in ~/.claude/skills instead of .claude/skills
        #[arg(long)]
        personal: bool,
        /// The description (what it does, and "Use when ...")
        #[arg(long, short)]
        description: Option<String>,
        /// Create it under this directory instead
        #[arg(long)]
        dir: Option<PathBuf>,
    },

    /// Start the language server (stdio)
    Lsp,

    /// Start the debug adapter (stdio)
    Dap,

    /// Serve skillsdbg's tools to an agent over MCP (stdio)
    #[command(
        after_help = "Register it with your agent:\n  claude mcp add skillsdbg -- skillsdbg mcp\n  codex mcp add skillsdbg -- skillsdbg mcp"
    )]
    Mcp,

    /// Set skillsdbg up for coding agents: install its skill, show the MCP setup
    Setup {
        /// Install the skill in ~/.claude/skills instead of this project
        #[arg(long)]
        personal: bool,
        /// Print what would happen and change nothing
        #[arg(long)]
        dry_run: bool,
    },

    /// Upload a run and get a link to share (needs a free account)
    Share {
        #[command(flatten)]
        skill: SkillArgs,
        /// Don't ask before uploading
        #[arg(long, short)]
        yes: bool,
        /// Print exactly what would be uploaded (masked), and upload nothing
        #[arg(long)]
        dry_run: bool,
        /// Share a run saved with `skillsdbg show … --json > run.json`, as-is
        #[arg(long, value_name = "FILE")]
        trace: Option<PathBuf>,
    },

    /// Connect your AgentSkillsPro account
    Login {
        /// Use an existing API key instead of the browser flow
        #[arg(long)]
        api_key: Option<String>,
    },

    /// Disconnect your AgentSkillsPro account
    Logout,

    /// Show the connected account
    Whoami,

    /// Debug .prompt.rtpl prompt templates
    Prompt {
        /// Persist the IR + response cache here for deterministic replay
        #[arg(long)]
        cache_dir: Option<PathBuf>,
        #[command(subcommand)]
        command: prompt::PromptCommand,
    },

    /// Show the detected model provider
    Config,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let filter = if cli.verbose {
        "skillsdbg=debug,skillsdbg_runtime=debug,skillsdbg_lsp=debug,skillsdbg_dap=debug"
    } else {
        "skillsdbg=warn,skillsdbg_runtime=warn,skillsdbg_slm=warn"
    };
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_env("SKILLSDBG_LOG")
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(filter)),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .try_init();

    let command = cli.command.unwrap_or(Commands::Doctor {
        path: None,
        json: cli.json,
        all: cli.all,
    });
    let result = match command {
        Commands::Doctor { path, json, all } => commands::doctor::run(path, json, all),
        Commands::Show { skill, json } => commands::show::run(skill.target(), json),
        Commands::Step { skill, no_pause } => commands::step::run(skill.target(), no_pause),
        Commands::Run {
            skill,
            prompt,
            model,
            json,
        } => commands::run::run(skill.target(), prompt, model, json).await,
        Commands::Check {
            explain: Some(code),
            ..
        } => explain(&code),
        Commands::Check {
            target,
            format,
            strict,
            quiet,
            explain: None,
            fix,
            fix_all,
        } => {
            let mode = match (fix, fix_all) {
                (_, true) => commands::check::FixMode::All,
                (true, _) => commands::check::FixMode::Safe,
                _ => commands::check::FixMode::None,
            };
            commands::check::run(target, format, strict, quiet, mode)
        }
        Commands::New {
            name,
            personal,
            description,
            dir,
        } => commands::new::run(&name, personal, description, dir),
        // tokio's stdin reader would keep the runtime alive after the
        // client says `exit`; leave as soon as the server returns.
        Commands::Lsp => {
            skillsdbg_lsp::run_server().await;
            std::process::exit(0)
        }
        Commands::Dap => {
            skillsdbg_dap::run_server().await;
            std::process::exit(0)
        }
        Commands::Mcp => mcp::serve().map(|_| true),
        Commands::Setup { personal, dry_run } => commands::setup::run(personal, dry_run),
        Commands::Share {
            skill,
            yes,
            dry_run,
            trace,
        } => commands::account::share(skill.target(), yes, dry_run, trace).await,
        Commands::Login { api_key } => commands::account::login(api_key).await,
        Commands::Logout => commands::account::logout().await,
        Commands::Whoami => commands::account::whoami().await,
        Commands::Prompt { cache_dir, command } => run_prompt(cache_dir, command).await,
        Commands::Config => prompt::show_config().map(|_| true),
    };

    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            anstream::eprintln!("{}error:{} {e:#}", ui::RED, ui::RESET);
            ExitCode::from(2)
        }
    }
}

async fn run_prompt(
    cache_dir: Option<PathBuf>,
    command: prompt::PromptCommand,
) -> anyhow::Result<bool> {
    if let Some(dir) = &cache_dir {
        skillsdbg_runtime::init_global_cache(skillsdbg_runtime::CacheConfig {
            cache_dir: Some(dir.clone()),
            ..Default::default()
        });
    }
    let result = prompt::run(command).await;
    if cache_dir.is_some() {
        let _ = skillsdbg_runtime::global_cache().persist();
    }
    result.map(|_| true)
}

fn explain(code: &str) -> anyhow::Result<bool> {
    match skillsdbg_core::check::CHECKS.iter().find(|c| c.0 == code) {
        Some((code, severity, what)) => {
            anstream::println!(
                "{}{code}{} ({}): {what}",
                ui::BOLD,
                ui::RESET,
                severity.label()
            );
            Ok(true)
        }
        None => {
            anstream::println!("Unknown code `{code}`. All checks:");
            for (code, severity, what) in skillsdbg_core::check::CHECKS {
                anstream::println!(
                    "  {}{code}{} {}{}{}  {what}",
                    ui::BOLD,
                    ui::RESET,
                    ui::DIM,
                    severity.label(),
                    ui::RESET
                );
            }
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn flags_work_after_skill_arguments() {
        let cli =
            Cli::try_parse_from(["skillsdbg", "show", "deploy", "prod", "--exec", "--", "-x"])
                .unwrap();
        let Some(Commands::Show { skill, .. }) = cli.command else {
            panic!()
        };
        assert!(skill.exec);
        assert_eq!(skill.args, vec!["prod", "-x"]);
    }

    /// The hand-written command list must name every visible subcommand.
    #[test]
    fn help_lists_every_command() {
        for sub in Cli::command().get_subcommands() {
            if sub.is_hide_set() {
                continue;
            }
            let name = sub.get_name();
            assert!(
                COMMAND_GROUPS.contains(&format!("  {name} ")),
                "COMMAND_GROUPS is missing `{name}`"
            );
        }
    }
}
