//! PromptDbg CLI - Debug your LLM prompts
//!
//! Usage:
//!   promptdbg run <file.prompt.rtpl>           Run a prompt file
//!   promptdbg debug <file.prompt.rtpl>         Debug a prompt file
//!   promptdbg analyze <file.prompt.rtpl>       Generate IR and lint
//!   promptdbg render <file.prompt.rtpl>        Render template only
//!   promptdbg test <file.prompt.rtpl>          Generate test cases
//!   promptdbg breakpoints <file.prompt.rtpl>   Suggest breakpoint locations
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

        /// Context file (JSON)
        #[arg(long)]
        context_file: Option<PathBuf>,
    },

    /// Show detected provider configuration
    Config,

    /// Generate test cases for a prompt
    Test {
        /// Path to the prompt file
        file: PathBuf,

        /// Target node ID (optional, tests all rules if not specified)
        #[arg(short, long)]
        node: Option<String>,

        /// Output format (json, pretty)
        #[arg(short, long, default_value = "pretty")]
        format: String,
    },

    /// Suggest breakpoint locations
    Breakpoints {
        /// Path to the prompt file
        file: PathBuf,

        /// Output format (json, pretty)
        #[arg(short, long, default_value = "pretty")]
        format: String,
    },

    /// Suggest and optionally apply fixes for lint issues
    Fix {
        /// Path to the prompt file
        file: PathBuf,

        /// Apply fixes automatically (default: preview only)
        #[arg(long)]
        apply: bool,

        /// Output format (json, pretty)
        #[arg(short, long, default_value = "pretty")]
        format: String,
    },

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
        Commands::Render { file, context, context_file } => {
            render_prompt(&file, context, context_file)
        }
        Commands::Config => {
            show_config()
        }
        Commands::Test { file, node, format } => {
            generate_tests(&file, node.as_deref(), &format).await
        }
        Commands::Breakpoints { file, format } => {
            suggest_breakpoints(&file, &format).await
        }
        Commands::Fix { file, apply, format } => {
            suggest_fixes(&file, apply, &format).await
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
        stop_on_entry: false,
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

        println!("=== Variables Used ({}) ===", result.variables_used.len());
        for access in &result.variable_accesses {
            println!("  {} = {} ({})", access.name, access.value, access.value_type);
            println!("    at line {}:{}", access.line + 1, access.column);
        }

        println!("\n=== Branches Evaluated ({}) ===", result.branches_taken.len());
        for branch in &result.branches_taken {
            let status = if branch.taken { "✓" } else { "✗" };
            println!("  {} [{}] {}", status, branch.branch_executed, branch.condition);
            if let Some(eval) = &branch.evaluated_value {
                println!("    evaluation: {}", eval);
            }
            println!("    lines {}-{}", branch.range.start_line + 1, branch.range.end_line + 1);
        }

        if !result.loop_iterations.is_empty() {
            println!("\n=== Loops ({}) ===", result.loop_iterations.len());
            for loop_info in &result.loop_iterations {
                println!("  for {} in {} ({} iterations)",
                    loop_info.variable, loop_info.collection, loop_info.iteration_count);
                println!("    lines {}-{}", loop_info.range.start_line + 1, loop_info.range.end_line + 1);
            }
        }

        if !result.warnings.is_empty() {
            println!("\n=== Warnings ({}) ===", result.warnings.len());
            for warning in &result.warnings {
                println!("  ⚠ {}", warning);
            }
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
        stop_on_entry: false,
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

fn render_prompt(file: &PathBuf, context: Option<String>, context_file: Option<PathBuf>) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let ctx = load_context(context, context_file)?;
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

async fn generate_tests(file: &PathBuf, target_node: Option<&str>, format: &str) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let provider_config = auto_detect_provider()
        .ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    info!("Using provider: {} ({})", provider_config.provider, provider_config.model);

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = analysis_client.generate_ir(&content, &file.display().to_string(), 1).await?;

    // Get target nodes - if specific node requested, use that; otherwise find all rules
    let target_nodes: Vec<&str> = if let Some(node_id) = target_node {
        vec![node_id]
    } else {
        ir.rules().iter().map(|r| r.id.as_str()).collect()
    };

    if target_nodes.is_empty() {
        println!("No rules found in prompt. Add @rule annotations to generate tests.");
        return Ok(());
    }

    info!("Generating tests for {} node(s)...", target_nodes.len());

    let mut all_tests = Vec::new();
    for node_id in &target_nodes {
        match analysis_client.generate_tests(&content, &ir, node_id).await {
            Ok(tests) => {
                all_tests.extend(tests);
            }
            Err(e) => {
                eprintln!("Warning: Failed to generate tests for {}: {}", node_id, e);
            }
        }
    }

    match format {
        "json" => {
            let output = serde_json::json!({
                "tests": all_tests,
                "target_nodes": target_nodes,
            });
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        _ => {
            println!("=== Generated Test Cases ({}) ===\n", all_tests.len());
            for test in &all_tests {
                use prompt_ir::TestKind;
                let kind_icon = match test.kind {
                    TestKind::Positive => "✓",
                    TestKind::Negative => "✗",
                    TestKind::Edge => "⚠",
                };
                println!("{} [{}] {}", kind_icon, test.kind, test.id);
                println!("  Target: {}", test.target_node_id);
                println!("  Input: \"{}\"", test.input);
                if let Some(expected) = &test.expected_behavior {
                    println!("  Expected: {}", expected);
                }
                if let Some(comment) = &test.comment {
                    println!("  Note: {}", comment);
                }
                println!();
            }
        }
    }

    Ok(())
}

async fn suggest_breakpoints(file: &PathBuf, format: &str) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let provider_config = auto_detect_provider()
        .ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    info!("Using provider: {} ({})", provider_config.provider, provider_config.model);

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = analysis_client.generate_ir(&content, &file.display().to_string(), 1).await?;

    info!("Suggesting breakpoints...");
    let suggestions = analysis_client.suggest_breakpoints(&content, &ir).await?;

    match format {
        "json" => {
            let output = serde_json::json!({
                "suggestions": suggestions,
            });
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        _ => {
            println!("=== Suggested Breakpoints ({}) ===\n", suggestions.len());

            // Sort by confidence
            let mut sorted = suggestions.clone();
            sorted.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));

            for suggestion in &sorted {
                let confidence_bar = "█".repeat((suggestion.confidence * 5.0) as usize);
                let confidence_empty = "░".repeat(5 - (suggestion.confidence * 5.0) as usize);
                println!(
                    "[{}{}] {} ({:.0}%)",
                    confidence_bar, confidence_empty,
                    suggestion.node_id,
                    suggestion.confidence * 100.0
                );
                println!("  {}\n", suggestion.reason);
            }

            // Show how to add breakpoints
            if !sorted.is_empty() {
                println!("To add a breakpoint, use: // @breakpoint BP:NAME");
                println!("Or set breakpoints by line number in VS Code.");
            }
        }
    }

    Ok(())
}

async fn run_lsp() -> Result<()> {
    prompt_lsp::run_server().await;
    Ok(())
}

async fn run_dap() -> Result<()> {
    prompt_dap::run_server().await;
    Ok(())
}

async fn suggest_fixes(file: &PathBuf, apply: bool, format: &str) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let provider_config = auto_detect_provider()
        .ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    info!("Using provider: {} ({})", provider_config.provider, provider_config.model);

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = analysis_client.generate_ir(&content, &file.display().to_string(), 1).await?;

    info!("Running linter...");
    let diagnostics = analysis_client.lint(&content, &ir).await?;

    if diagnostics.is_empty() {
        println!("No issues found. File is clean.");
        return Ok(());
    }

    info!("Generating fixes for {} issue(s)...", diagnostics.len());
    let fixes = analysis_client.suggest_fixes(&content, &diagnostics).await?;

    if fixes.is_empty() {
        println!("No automatic fixes available for the {} issue(s) found.", diagnostics.len());
        return Ok(());
    }

    match format {
        "json" => {
            let output = serde_json::json!({
                "diagnostics": diagnostics,
                "fixes": fixes,
            });
            println!("{}", serde_json::to_string_pretty(&output)?);
        }
        _ => {
            println!("=== Diagnostics ({}) ===\n", diagnostics.len());
            for diag in &diagnostics {
                println!("  [{:?}] Line {}: {}", diag.severity, diag.range.start_line + 1, diag.message);
                println!("    Code: {}\n", diag.code.as_deref().unwrap_or("unknown"));
            }

            println!("=== Suggested Fixes ({}) ===\n", fixes.len());
            for fix in &fixes {
                let preferred = if fix.is_preferred { " [preferred]" } else { "" };
                println!("{}{}", fix.title, preferred);
                println!("  Fixes: {}", fix.diagnostic_code);
                println!("  Edits: {} change(s)", fix.edits.len());
                for edit in &fix.edits {
                    let preview = if edit.new_text.len() > 40 {
                        format!("{}...", &edit.new_text[..40])
                    } else {
                        edit.new_text.clone()
                    };
                    println!("    Line {}:{}-{}:{} → \"{}\"",
                        edit.start_line + 1, edit.start_col,
                        edit.end_line + 1, edit.end_col,
                        preview.replace('\n', "\\n"));
                }
                println!();
            }

            if apply {
                // Apply fixes to the file
                let mut modified_content = content.clone();
                let lines: Vec<&str> = content.lines().collect();

                // Sort edits by position (reverse order to apply from end to start)
                let mut all_edits: Vec<_> = fixes.iter()
                    .flat_map(|f| f.edits.iter())
                    .collect();
                all_edits.sort_by(|a, b| {
                    (b.start_line, b.start_col).cmp(&(a.start_line, a.start_col))
                });

                // Apply edits (this is simplified - a robust impl would handle overlaps)
                for edit in all_edits {
                    let start_offset = lines.iter()
                        .take(edit.start_line as usize)
                        .map(|l| l.len() + 1)
                        .sum::<usize>() + edit.start_col as usize;
                    let end_offset = lines.iter()
                        .take(edit.end_line as usize)
                        .map(|l| l.len() + 1)
                        .sum::<usize>() + edit.end_col as usize;

                    if start_offset <= modified_content.len() && end_offset <= modified_content.len() {
                        modified_content.replace_range(start_offset..end_offset, &edit.new_text);
                    }
                }

                std::fs::write(file, &modified_content)
                    .with_context(|| format!("Failed to write file: {}", file.display()))?;

                println!("Applied {} fix(es) to {}", fixes.len(), file.display());
            } else {
                println!("Run with --apply to apply these fixes.");
            }
        }
    }

    Ok(())
}
