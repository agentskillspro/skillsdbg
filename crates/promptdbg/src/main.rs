//! PromptDbg CLI - Debug your LLM prompts
//!
//! Usage:
//!   promptdbg run <file.prompt.rtpl>           Run a prompt file
//!   promptdbg debug <file.prompt.rtpl>         Debug a prompt file
//!   promptdbg analyze <file.prompt.rtpl>       Generate IR and lint
//!   promptdbg render <file.prompt.rtpl>        Render template only
//!   promptdbg lsp                              Start Language Server
//!   promptdbg dap                              Start Debug Adapter

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use prompt_config::auto_detect_provider;
use prompt_ir::AnalysisConfig;
use prompt_runtime::DebugConfig;
use prompt_slm::{AnalysisClient, AnalysisProvider};
use serde_json::Value;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser)]
#[command(name = "promptdbg")]
#[command(about = "Debug your LLM prompts", long_about = None)]
struct Cli {
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a prompt file
    Run {
        /// Path to the prompt file
        file: PathBuf,

        /// JSON context for template variables
        #[arg(short, long)]
        context: Option<String>,

        /// Context file (JSON)
        #[arg(long)]
        context_file: Option<PathBuf>,
    },

    /// Debug a prompt file (with breakpoints)
    Debug {
        /// Path to the prompt file
        file: PathBuf,

        /// JSON context for template variables
        #[arg(short, long)]
        context: Option<String>,

        /// Template-only mode (no LLM call)
        #[arg(long)]
        template_only: bool,
    },

    /// Analyze a prompt file (generate IR and lint)
    Analyze {
        /// Path to the prompt file
        file: PathBuf,

        /// Output format (json, pretty)
        #[arg(short, long, default_value = "pretty")]
        format: String,
    },

    /// Render a prompt template (no LLM call)
    Render {
        /// Path to the prompt file
        file: PathBuf,

        /// JSON context for template variables
        #[arg(short, long)]
        context: Option<String>,
    },

    /// Show detected provider configuration
    Config,

    /// Start the Language Server Protocol server
    Lsp,

    /// Start the Debug Adapter Protocol server
    Dap,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let level = if cli.verbose { Level::DEBUG } else { Level::INFO };
    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .with_target(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    match cli.command {
        Commands::Run { file, context, context_file } => {
            run_prompt(&file, context, context_file).await
        }
        Commands::Debug { file, context, template_only } => {
            debug_prompt(&file, context, template_only).await
        }
        Commands::Analyze { file, format } => {
            analyze_prompt(&file, &format).await
        }
        Commands::Render { file, context } => {
            render_prompt(&file, context)
        }
        Commands::Config => {
            show_config()
        }
        Commands::Lsp => {
            run_lsp().await
        }
        Commands::Dap => {
            run_dap().await
        }
    }
}

async fn run_prompt(file: &PathBuf, context: Option<String>, context_file: Option<PathBuf>) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let ctx = load_context(context, context_file)?;

    // Get provider config
    let provider_config = auto_detect_provider()
        .ok_or_else(|| anyhow::anyhow!("No provider configured. Set OPENAI_API_KEY or ANTHROPIC_API_KEY"))?;

    info!("Using provider: {} ({})", provider_config.provider, provider_config.model);

    // Generate IR
    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;
    let ir = analysis_client.generate_ir(&content, &file.display().to_string(), 1).await?;

    info!("Generated IR with {} nodes", ir.nodes.len());

    // Execute
    let debug_config = DebugConfig {
        context: ctx,
        breakpoints: Vec::new(),
        template_only: false,
    };

    let trace = prompt_runtime::execute(&content, &ir, &provider_config, &debug_config).await?;

    if let Some(answer) = &trace.final_answer {
        println!("\n{}", answer);
    }

    Ok(())
}

async fn debug_prompt(file: &PathBuf, context: Option<String>, template_only: bool) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let ctx = load_context(context, None)?;

    if template_only {
        let result = prompt_runtime::execute_template_only(&content, &ctx)?;
        println!("=== Rendered Template ===\n{}\n", result.output);
        println!("=== Variables Used ===");
        for var in &result.variables_used {
            println!("  - {}", var);
        }
        println!("\n=== Branches Taken ===");
        for branch in &result.branches_taken {
            println!("  - {} = {}", branch.condition, branch.taken);
        }
        return Ok(());
    }

    // Full debug mode
    let provider_config = auto_detect_provider()
        .ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;
    let ir = analysis_client.generate_ir(&content, &file.display().to_string(), 1).await?;

    let debug_config = DebugConfig {
        context: ctx,
        breakpoints: Vec::new(),
        template_only: false,
    };

    let trace = prompt_runtime::execute(&content, &ir, &provider_config, &debug_config).await?;

    println!("=== Execution Trace ===");
    for step in &trace.steps {
        println!("[{}] {} - {}", step.index, step.kind, step.explanation.as_deref().unwrap_or(""));
    }

    if let Some(answer) = &trace.final_answer {
        println!("\n=== Final Answer ===\n{}", answer);
    }

    Ok(())
}

async fn analyze_prompt(file: &PathBuf, format: &str) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let provider_config = auto_detect_provider()
        .ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = analysis_client.generate_ir(&content, &file.display().to_string(), 1).await?;

    info!("Running linter...");
    let diagnostics = analysis_client.lint(&content, &ir).await?;

    match format {
        "json" => {
            let output = serde_json::json!({
                "ir": ir,
                "diagnostics": diagnostics,
            });
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        _ => {
            println!("=== IR Nodes ({}) ===", ir.nodes.len());
            for node in &ir.nodes {
                println!("  [{:?}] {} - {}", node.kind, node.id, node.label.as_deref().unwrap_or(""));
            }

            println!("\n=== Diagnostics ({}) ===", diagnostics.len());
            for diag in &diagnostics {
                println!("  [{:?}] Line {}: {}", diag.severity, diag.range.start_line, diag.message);
            }
        }
    }

    Ok(())
}

fn render_prompt(file: &PathBuf, context: Option<String>) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let ctx = load_context(context, None)?;
    let result = prompt_template::render(&content, &ctx)?;

    println!("{}", result.output);

    Ok(())
}

fn show_config() -> Result<()> {
    println!("=== Provider Auto-Detection ===\n");

    let env_vars = [
        ("OPENAI_API_KEY", "OpenAI", "gpt-4"),
        ("ANTHROPIC_API_KEY", "Anthropic", "claude-sonnet-4-20250514"),
    ];

    for (env_var, provider, model) in env_vars {
        let status = if std::env::var(env_var).is_ok() {
            "✓ Set"
        } else {
            "✗ Not set"
        };
        println!("  {} {} → {} ({})", status, env_var, provider, model);
    }

    println!();

    if let Some(config) = auto_detect_provider() {
        println!("Active provider: {} ({})", config.provider, config.model);
    } else {
        println!("No provider auto-detected. Set an API key environment variable.");
    }

    Ok(())
}

fn load_context(json_str: Option<String>, file: Option<PathBuf>) -> Result<Value> {
    if let Some(path) = file {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read context file: {}", path.display()))?;
        return serde_json::from_str(&content)
            .with_context(|| "Failed to parse context file as JSON");
    }

    if let Some(json) = json_str {
        return serde_json::from_str(&json)
            .with_context(|| "Failed to parse context as JSON");
    }

    Ok(Value::Object(Default::default()))
}

async fn run_lsp() -> Result<()> {
    prompt_lsp::run_server().await;
    Ok(())
}

async fn run_dap() -> Result<()> {
    prompt_dap::run_server().await;
    Ok(())
}
