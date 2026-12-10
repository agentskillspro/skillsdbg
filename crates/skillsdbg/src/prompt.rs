//! `skillsdbg prompt …`: debugging plain prompt templates (`.prompt.rtpl`):
//! rendering, IR analysis, coverage, mutation testing and test generation.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;
use serde_json::Value;
use skillsdbg_config::auto_detect_provider;
use skillsdbg_ir::AnalysisConfig;
use skillsdbg_runtime::DebugConfig;
use skillsdbg_slm::{AnalysisClient, AnalysisProvider};
use tracing::info;

/// How to build the prompt IR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum IrEngine {
    /// Deterministic: build IR from explicit `// @rule`/`@condition`/`@breakpoint`
    /// annotations only. No LLM, no API key, byte-identical output across runs.
    Annotation,
    /// LLM-backed inference via the analysis provider (non-deterministic).
    #[default]
    Llm,
}

/// Kill-detection oracle for mutation testing (used in the oracle ablation).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum OracleKind {
    /// Kill when any observable behavior differs (output, covered rules, branches).
    #[default]
    Trace,
    /// Kill only when the rendered output text differs.
    Output,
}

#[derive(Subcommand)]
pub enum PromptCommand {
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

        /// IR engine: `llm` (inferred, default) or `annotation` (deterministic, no provider)
        #[arg(long, value_enum, default_value_t = IrEngine::Llm)]
        engine: IrEngine,

        /// Skip linting (emit IR only) — avoids a second LLM call per invocation
        #[arg(long)]
        no_lint: bool,

        /// Ablation: lint against an EMPTY IR (no structural context) to measure the
        /// contribution of the IR to the linter's findings
        #[arg(long)]
        ablate_ir: bool,

        /// Skip the deterministic static lint (e.g. unreachable-rule), leaving only
        /// the LLM diagnostics — used to isolate the LLM linter in studies
        #[arg(long)]
        no_static_lint: bool,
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

    /// Measure how a set of input contexts covers a prompt's structure
    Coverage {
        /// Path to the prompt file
        file: PathBuf,

        /// JSON file with an array of context objects (defaults to a single empty context)
        #[arg(long)]
        contexts: Option<PathBuf>,

        /// IR engine: `annotation` (deterministic, default) or `llm` (inferred)
        #[arg(long, value_enum, default_value_t = IrEngine::Annotation)]
        engine: IrEngine,

        /// Output format (json, pretty)
        #[arg(short, long, default_value = "pretty")]
        format: String,
    },

    /// Generate input contexts that exercise a prompt's branches (deterministic)
    GenContexts {
        /// Path to the prompt file
        file: PathBuf,

        /// Write the contexts JSON array here (prints to stdout if omitted)
        #[arg(long)]
        out: Option<PathBuf>,
    },

    /// Run mutation testing on a prompt (mutation score over input contexts)
    Mutate {
        /// Path to the prompt file
        file: PathBuf,

        /// JSON file with an array of context objects (defaults to a single empty context)
        #[arg(long)]
        contexts: Option<PathBuf>,

        /// IR engine: `annotation` (deterministic, default) or `llm` (inferred)
        #[arg(long, value_enum, default_value_t = IrEngine::Annotation)]
        engine: IrEngine,

        /// Only list the generated mutants; do not run the suite
        #[arg(long)]
        list: bool,

        /// Kill-detection oracle: `trace` (default) or `output` (output-only ablation)
        #[arg(long, value_enum, default_value_t = OracleKind::Trace)]
        oracle: OracleKind,

        /// Output format (json, pretty)
        #[arg(short, long, default_value = "pretty")]
        format: String,
    },

    /// Batch-measure coverage (and optionally mutation) over a corpus directory
    Bench {
        /// Directory of `.prompt.rtpl` files (searched recursively)
        dir: PathBuf,

        /// JSON file with an array of context objects, shared across all prompts
        #[arg(long)]
        contexts: Option<PathBuf>,

        /// Directory of per-prompt contexts: for `foo.prompt.rtpl`, uses
        /// `<dir>/foo.contexts.json` when present (falls back to --contexts)
        #[arg(long)]
        contexts_dir: Option<PathBuf>,

        /// Also run mutation testing per prompt
        #[arg(long)]
        mutation: bool,

        /// Output format (csv, json)
        #[arg(short, long, default_value = "csv")]
        format: String,
    },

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
}

/// Run a `skillsdbg prompt` subcommand.
pub async fn run(command: PromptCommand) -> Result<()> {
    match command {
        PromptCommand::Run {
            file,
            context,
            context_file,
        } => run_prompt(&file, context, context_file).await,
        PromptCommand::Debug {
            file,
            context,
            template_only,
        } => debug_prompt(&file, context, template_only).await,
        PromptCommand::Analyze {
            file,
            format,
            engine,
            no_lint,
            ablate_ir,
            no_static_lint,
        } => analyze_prompt(&file, &format, engine, no_lint, ablate_ir, no_static_lint).await,
        PromptCommand::Render {
            file,
            context,
            context_file,
        } => render_prompt(&file, context, context_file),
        PromptCommand::Coverage {
            file,
            contexts,
            engine,
            format,
        } => coverage_cmd(&file, contexts.as_deref(), engine, &format).await,
        PromptCommand::GenContexts { file, out } => gen_contexts_cmd(&file, out.as_deref()),
        PromptCommand::Mutate {
            file,
            contexts,
            engine,
            list,
            oracle,
            format,
        } => mutate_cmd(&file, contexts.as_deref(), engine, list, oracle, &format).await,
        PromptCommand::Bench {
            dir,
            contexts,
            contexts_dir,
            mutation,
            format,
        } => {
            bench_cmd(
                &dir,
                contexts.as_deref(),
                contexts_dir.as_deref(),
                mutation,
                &format,
            )
            .await
        }
        PromptCommand::Test { file, node, format } => {
            generate_tests(&file, node.as_deref(), &format).await
        }
        PromptCommand::Breakpoints { file, format } => suggest_breakpoints(&file, &format).await,
        PromptCommand::Fix {
            file,
            apply,
            format,
        } => suggest_fixes(&file, apply, &format).await,
    }
}

async fn run_prompt(
    file: &PathBuf,
    context: Option<String>,
    context_file: Option<PathBuf>,
) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let ctx = load_context(context, context_file)?;

    // Get provider config
    let provider_config = auto_detect_provider().ok_or_else(|| {
        anyhow::anyhow!("No provider configured. Set OPENAI_API_KEY or ANTHROPIC_API_KEY")
    })?;

    info!(
        "Using provider: {} ({})",
        provider_config.provider, provider_config.model
    );

    // Generate IR
    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;
    let ir = generate_ir_cached(&analysis_client, &content, &file.display().to_string()).await?;

    info!("Generated IR with {} nodes", ir.nodes.len());

    // Execute
    let debug_config = DebugConfig {
        context: ctx,
        breakpoints: Vec::new(),
        template_only: false,
        stop_on_entry: false,
    };

    let trace = skillsdbg_runtime::execute(&content, &ir, &provider_config, &debug_config).await?;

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
        let result = skillsdbg_runtime::execute_template_only(&content, &ctx)?;

        println!("=== Rendered Template ===\n{}\n", result.output);

        println!("=== Variables Used ({}) ===", result.variables_used.len());
        for access in &result.variable_accesses {
            println!(
                "  {} = {} ({})",
                access.name, access.value, access.value_type
            );
            println!("    at line {}:{}", access.line + 1, access.column);
        }

        println!(
            "\n=== Branches Evaluated ({}) ===",
            result.branches_taken.len()
        );
        for branch in &result.branches_taken {
            let status = if branch.taken { "✓" } else { "✗" };
            println!(
                "  {} [{}] {}",
                status, branch.branch_executed, branch.condition
            );
            if let Some(eval) = &branch.evaluated_value {
                println!("    evaluation: {}", eval);
            }
            println!(
                "    lines {}-{}",
                branch.range.start_line + 1,
                branch.range.end_line + 1
            );
        }

        if !result.loop_iterations.is_empty() {
            println!("\n=== Loops ({}) ===", result.loop_iterations.len());
            for loop_info in &result.loop_iterations {
                println!(
                    "  for {} in {} ({} iterations)",
                    loop_info.variable, loop_info.collection, loop_info.iteration_count
                );
                println!(
                    "    lines {}-{}",
                    loop_info.range.start_line + 1,
                    loop_info.range.end_line + 1
                );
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
    let provider_config =
        auto_detect_provider().ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;
    let ir = generate_ir_cached(&analysis_client, &content, &file.display().to_string()).await?;

    let debug_config = DebugConfig {
        context: ctx,
        breakpoints: Vec::new(),
        template_only: false,
        stop_on_entry: false,
    };

    let trace = skillsdbg_runtime::execute(&content, &ir, &provider_config, &debug_config).await?;

    println!("=== Execution Trace ===");
    for step in &trace.steps {
        println!(
            "[{}] {} - {}",
            step.index,
            step.kind,
            step.explanation.as_deref().unwrap_or("")
        );
    }

    if let Some(answer) = &trace.final_answer {
        println!("\n=== Final Answer ===\n{}", answer);
    }

    Ok(())
}

async fn analyze_prompt(
    file: &PathBuf,
    format: &str,
    engine: IrEngine,
    no_lint: bool,
    ablate_ir: bool,
    no_static_lint: bool,
) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;
    let uri = file.display().to_string();

    // Build the IR and keep an analysis client (if a provider is available) for linting.
    let (ir, client) = match engine {
        IrEngine::Annotation => {
            info!("Building deterministic IR from annotations...");
            let ir = skillsdbg_template::build_ir(&content, &uri, 1);
            let client = auto_detect_provider()
                .map(|pc| AnalysisClient::new(AnalysisConfig::from(&pc)))
                .transpose()?;
            (ir, client)
        }
        IrEngine::Llm => {
            let provider_config =
                auto_detect_provider().ok_or_else(|| anyhow::anyhow!("No provider configured"))?;
            let analysis_client = AnalysisClient::new(AnalysisConfig::from(&provider_config))?;
            info!("Generating IR...");
            let ir = generate_ir_cached(&analysis_client, &content, &uri).await?;
            (ir, Some(analysis_client))
        }
    };

    // Deterministic static diagnostics (e.g. unreachable rules), provider-free.
    let mut diagnostics = if no_static_lint {
        Vec::new()
    } else {
        skillsdbg_runtime::unreachable_rules(&ir, &content)
    };
    if !no_lint {
        if let Some(client) = &client {
            // For the IR-context ablation, lint against an empty IR so the only
            // difference from the normal run is the presence of structural context.
            let lint_ir = if ablate_ir {
                info!("Running LLM linter WITHOUT IR context (ablation)...");
                skillsdbg_ir::PromptIR::new(uri.clone(), 1)
            } else {
                info!("Running LLM linter...");
                ir.clone()
            };
            diagnostics.extend(client.lint(&content, &lint_ir).await.unwrap_or_default());
        } else {
            info!("No provider configured; static diagnostics only.");
        }
    }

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
                println!(
                    "  [{:?}] {} - {}",
                    node.kind,
                    node.id,
                    node.label.as_deref().unwrap_or("")
                );
            }

            println!("\n=== Diagnostics ({}) ===", diagnostics.len());
            for diag in &diagnostics {
                println!(
                    "  [{:?}] Line {}: {}",
                    diag.severity, diag.range.start_line, diag.message
                );
            }
        }
    }

    Ok(())
}

fn render_prompt(
    file: &PathBuf,
    context: Option<String>,
    context_file: Option<PathBuf>,
) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let ctx = load_context(context, context_file)?;
    let result = skillsdbg_template::render(&content, &ctx)?;

    println!("{}", result.output);

    Ok(())
}

pub fn show_config() -> Result<()> {
    println!("=== Provider Auto-Detection ===\n");

    let env_vars = [
        ("OPENAI_API_KEY", "OpenAI", "gpt-4"),
        ("ANTHROPIC_API_KEY", "Anthropic", "claude-opus-5-5"),
        ("OLLAMA_API_KEY", "OllamaCloud", "gpt-oss:120b"),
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

#[derive(serde::Serialize)]
struct BenchRow {
    file: String,
    total_rules: usize,
    rule_coverage_structural: f64,
    rule_coverage_trace: f64,
    condition_coverage: f64,
    branch_coverage: f64,
    total_rule_pairs: usize,
    rule_pair_coverage: f64,
    mutation_score: Option<f64>,
    total_mutants: Option<usize>,
    killed_mutants: Option<usize>,
}

/// Recursively collect `.prompt.rtpl` files under `dir`.
fn collect_prompts(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory: {}", dir.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            collect_prompts(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rtpl") {
            out.push(path);
        }
    }
    Ok(())
}

/// The base name of a prompt file, with `.prompt.rtpl`/`.rtpl` stripped.
fn prompt_stem(file: &Path) -> String {
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name.strip_suffix(".prompt.rtpl")
        .or_else(|| name.strip_suffix(".rtpl"))
        .unwrap_or(name)
        .to_string()
}

async fn bench_cmd(
    dir: &Path,
    contexts_path: Option<&Path>,
    contexts_dir: Option<&Path>,
    mutation: bool,
    format: &str,
) -> Result<()> {
    let mut files = Vec::new();
    collect_prompts(dir, &mut files)?;
    files.sort();
    let shared_contexts = load_contexts(contexts_path)?;

    let mut rows = Vec::with_capacity(files.len());
    let mut skipped = 0usize;
    for file in &files {
        let uri = file.display().to_string();
        let content = match std::fs::read_to_string(file) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("skip {uri}: {e}");
                skipped += 1;
                continue;
            }
        };
        // Prefer per-prompt contexts when a contexts dir is given.
        let per_prompt = contexts_dir
            .map(|d| d.join(format!("{}.contexts.json", prompt_stem(file))))
            .filter(|p| p.exists());
        let contexts = match &per_prompt {
            Some(p) => load_contexts(Some(p.as_path()))?,
            None => shared_contexts.clone(),
        };
        let ir = skillsdbg_template::build_ir(&content, &uri, 1);
        // A single prompt that fails to render (e.g. a loop over a variable the shared
        // contexts don't define) must not abort the whole corpus run.
        let cov = match skillsdbg_runtime::compute_coverage(&ir, &content, &contexts).await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("skip {uri}: {e}");
                skipped += 1;
                continue;
            }
        };
        let (mutation_score, total_mutants, killed_mutants) = if mutation {
            match skillsdbg_runtime::run_mutation_testing_default(&ir, &content, &contexts) {
                Ok(m) => (
                    Some(m.mutation_score),
                    Some(m.total_mutants),
                    Some(m.killed),
                ),
                Err(_) => (None, None, None),
            }
        } else {
            (None, None, None)
        };
        rows.push(BenchRow {
            file: uri,
            total_rules: cov.total_rules,
            rule_coverage_structural: cov.rule_coverage_structural,
            rule_coverage_trace: cov.rule_coverage_trace,
            condition_coverage: cov.condition_coverage,
            branch_coverage: cov.branch_coverage,
            total_rule_pairs: cov.total_rule_pairs,
            rule_pair_coverage: cov.rule_pair_coverage,
            mutation_score,
            total_mutants,
            killed_mutants,
        });
    }
    if skipped > 0 {
        eprintln!(
            "bench: {} prompt(s) measured, {} skipped",
            rows.len(),
            skipped
        );
    }

    match format {
        "json" => println!("{}", serde_json::to_string_pretty(&rows)?),
        _ => {
            println!("file,total_rules,rule_cov_structural,rule_cov_trace,condition_cov,branch_cov,total_rule_pairs,rule_pair_cov,mutation_score,total_mutants,killed_mutants");
            let opt_f = |v: Option<f64>| v.map(|x| format!("{x:.4}")).unwrap_or_default();
            let opt_u = |v: Option<usize>| v.map(|x| x.to_string()).unwrap_or_default();
            for r in &rows {
                println!(
                    "{},{},{:.4},{:.4},{:.4},{:.4},{},{:.4},{},{},{}",
                    r.file,
                    r.total_rules,
                    r.rule_coverage_structural,
                    r.rule_coverage_trace,
                    r.condition_coverage,
                    r.branch_coverage,
                    r.total_rule_pairs,
                    r.rule_pair_coverage,
                    opt_f(r.mutation_score),
                    opt_u(r.total_mutants),
                    opt_u(r.killed_mutants),
                );
            }
        }
    }
    Ok(())
}

/// Generate IR via the analysis provider, served from the content-addressed IR
/// cache when available. With `--cache-dir` this gives cross-invocation replay.
async fn generate_ir_cached(
    client: &AnalysisClient,
    content: &str,
    uri: &str,
) -> Result<skillsdbg_ir::PromptIR> {
    if let Some(ir) = skillsdbg_runtime::global_cache().get_ir(content) {
        return Ok(ir);
    }
    let ir = client.generate_ir(content, uri, 1).await?;
    skillsdbg_runtime::global_cache().put_ir(content, ir.clone());
    Ok(ir)
}

fn gen_contexts_cmd(file: &Path, out: Option<&Path>) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;
    let contexts = skillsdbg_template::generate_contexts(&content);
    let json = serde_json::to_string_pretty(&contexts)?;
    match out {
        Some(path) => {
            std::fs::write(path, &json)
                .with_context(|| format!("Failed to write {}", path.display()))?;
            info!("Wrote {} contexts to {}", contexts.len(), path.display());
        }
        None => println!("{json}"),
    }
    Ok(())
}

async fn coverage_cmd(
    file: &Path,
    contexts_path: Option<&Path>,
    engine: IrEngine,
    format: &str,
) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;
    let uri = file.display().to_string();

    let ir = match engine {
        IrEngine::Annotation => skillsdbg_template::build_ir(&content, &uri, 1),
        IrEngine::Llm => {
            let provider_config = auto_detect_provider().ok_or_else(|| {
                anyhow::anyhow!("No provider configured (required for --engine llm)")
            })?;
            let analysis_client = AnalysisClient::new(AnalysisConfig::from(&provider_config))?;
            generate_ir_cached(&analysis_client, &content, &uri).await?
        }
    };

    let contexts = load_contexts(contexts_path)?;
    let report = skillsdbg_runtime::compute_coverage(&ir, &content, &contexts).await?;

    match format {
        "json" => println!("{}", serde_json::to_string_pretty(&report)?),
        _ => print_coverage_pretty(&report),
    }
    Ok(())
}

/// Load input contexts from a JSON file. Accepts an array of objects or a single
/// object. Returns an empty vec when no path is given (coverage then uses `{}`).
fn load_contexts(path: Option<&Path>) -> Result<Vec<Value>> {
    let Some(path) = path else {
        return Ok(Vec::new());
    };
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read contexts file: {}", path.display()))?;
    let value: Value = serde_json::from_str(&raw)
        .with_context(|| format!("Failed to parse contexts JSON: {}", path.display()))?;
    match value {
        Value::Array(arr) => Ok(arr),
        other => Ok(vec![other]),
    }
}

fn print_coverage_pretty(r: &skillsdbg_runtime::CoverageReport) {
    let pct = |x: f64| x * 100.0;
    println!(
        "=== Coverage: {} ({} input{}) ===\n",
        r.uri,
        r.num_inputs,
        if r.num_inputs == 1 { "" } else { "s" }
    );
    println!(
        "Rule coverage (structural): {}/{} ({:.0}%)",
        r.covered_rules_structural,
        r.total_rules,
        pct(r.rule_coverage_structural)
    );
    println!(
        "Rule coverage (trace):      {}/{} ({:.0}%)",
        r.covered_rules_trace,
        r.total_rules,
        pct(r.rule_coverage_trace)
    );
    if !r.uncovered_rules_structural.is_empty() {
        println!(
            "  Uncovered rules: {}",
            r.uncovered_rules_structural.join(", ")
        );
    }
    println!(
        "Condition coverage:         {}/{} ({:.0}%)",
        r.covered_conditions,
        r.total_conditions,
        pct(r.condition_coverage)
    );
    println!(
        "Branch outcome coverage:    {}/{} ({:.0}%)",
        r.covered_branch_outcomes,
        r.total_branch_outcomes,
        pct(r.branch_coverage)
    );
    for b in &r.branches {
        let mark = |seen: bool| if seen { "✓" } else { "✗" };
        println!(
            "  L{} if {} → true {} | false {}",
            b.condition_line + 1,
            b.condition,
            mark(b.true_seen),
            mark(b.false_seen)
        );
    }
    println!(
        "Rule-pair coverage:         {}/{} ({:.0}%)",
        r.covered_rule_pairs,
        r.total_rule_pairs,
        pct(r.rule_pair_coverage)
    );
}

async fn mutate_cmd(
    file: &Path,
    contexts_path: Option<&Path>,
    engine: IrEngine,
    list: bool,
    oracle: OracleKind,
    format: &str,
) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;
    let uri = file.display().to_string();

    if list {
        let mutants = skillsdbg_runtime::generate_mutants(&content);
        match format {
            "json" => println!("{}", serde_json::to_string_pretty(&mutants)?),
            _ => {
                println!("=== {} mutants ===", mutants.len());
                for m in &mutants {
                    println!("  {:<22} {}", m.id, m.description);
                }
            }
        }
        return Ok(());
    }

    let ir = match engine {
        IrEngine::Annotation => skillsdbg_template::build_ir(&content, &uri, 1),
        IrEngine::Llm => {
            let provider_config = auto_detect_provider().ok_or_else(|| {
                anyhow::anyhow!("No provider configured (required for --engine llm)")
            })?;
            let analysis_client = AnalysisClient::new(AnalysisConfig::from(&provider_config))?;
            generate_ir_cached(&analysis_client, &content, &uri).await?
        }
    };

    let contexts = load_contexts(contexts_path)?;
    let report = match oracle {
        OracleKind::Trace => skillsdbg_runtime::run_mutation_testing(
            &ir,
            &content,
            &contexts,
            &skillsdbg_runtime::TraceOracle,
        )?,
        OracleKind::Output => skillsdbg_runtime::run_mutation_testing(
            &ir,
            &content,
            &contexts,
            &skillsdbg_runtime::OutputOracle,
        )?,
    };

    match format {
        "json" => println!("{}", serde_json::to_string_pretty(&report)?),
        _ => print_mutation_pretty(&report),
    }
    Ok(())
}

fn print_mutation_pretty(r: &skillsdbg_runtime::MutationReport) {
    println!(
        "=== Mutation testing: {} ({} input{}) ===\n",
        r.uri,
        r.num_inputs,
        if r.num_inputs == 1 { "" } else { "s" }
    );
    println!(
        "Mutation score: {}/{} killed ({:.0}%)",
        r.killed,
        r.total_mutants,
        r.mutation_score * 100.0
    );
    println!("\nBy operator:");
    for (op, stats) in &r.by_operator {
        // Metadata-only mutants edit annotation comments, which are stripped
        // before the prompt reaches the model, so no output-based oracle can see
        // them. Call the two classes out rather than reporting one total.
        let class = if stats.metadata_only == 0 {
            String::new()
        } else {
            format!(
                "  ({} metadata-only, {} body-carrying)",
                stats.metadata_only,
                stats.total - stats.metadata_only
            )
        };
        println!("  {:<16} {}/{}{}", op, stats.killed, stats.total, class);
    }
    if !r.survivors.is_empty() {
        println!("\nSurvived ({}):", r.survivors.len());
        for s in &r.survivors {
            println!("  {:<22} {}", s.id, s.description);
        }
    }
}

fn load_context(json_str: Option<String>, file: Option<PathBuf>) -> Result<Value> {
    if let Some(path) = file {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read context file: {}", path.display()))?;
        return serde_json::from_str(&content)
            .with_context(|| "Failed to parse context file as JSON");
    }

    if let Some(json) = json_str {
        return serde_json::from_str(&json).with_context(|| "Failed to parse context as JSON");
    }

    Ok(Value::Object(Default::default()))
}

async fn generate_tests(file: &PathBuf, target_node: Option<&str>, format: &str) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let provider_config =
        auto_detect_provider().ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    info!(
        "Using provider: {} ({})",
        provider_config.provider, provider_config.model
    );

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = generate_ir_cached(&analysis_client, &content, &file.display().to_string()).await?;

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
                use skillsdbg_ir::TestKind;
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

    let provider_config =
        auto_detect_provider().ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    info!(
        "Using provider: {} ({})",
        provider_config.provider, provider_config.model
    );

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = generate_ir_cached(&analysis_client, &content, &file.display().to_string()).await?;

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
            sorted.sort_by(|a, b| {
                b.confidence
                    .partial_cmp(&a.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            for suggestion in &sorted {
                let confidence_bar = "█".repeat((suggestion.confidence * 5.0) as usize);
                let confidence_empty = "░".repeat(5 - (suggestion.confidence * 5.0) as usize);
                println!(
                    "[{}{}] {} ({:.0}%)",
                    confidence_bar,
                    confidence_empty,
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

async fn suggest_fixes(file: &PathBuf, apply: bool, format: &str) -> Result<()> {
    let content = std::fs::read_to_string(file)
        .with_context(|| format!("Failed to read file: {}", file.display()))?;

    let provider_config =
        auto_detect_provider().ok_or_else(|| anyhow::anyhow!("No provider configured"))?;

    info!(
        "Using provider: {} ({})",
        provider_config.provider, provider_config.model
    );

    let analysis_config = AnalysisConfig::from(&provider_config);
    let analysis_client = AnalysisClient::new(analysis_config)?;

    info!("Generating IR...");
    let ir = generate_ir_cached(&analysis_client, &content, &file.display().to_string()).await?;

    info!("Running linter...");
    let diagnostics = analysis_client.lint(&content, &ir).await?;

    if diagnostics.is_empty() {
        println!("No issues found. File is clean.");
        return Ok(());
    }

    info!("Generating fixes for {} issue(s)...", diagnostics.len());
    let fixes = analysis_client
        .suggest_fixes(&content, &diagnostics)
        .await?;

    if fixes.is_empty() {
        println!(
            "No automatic fixes available for the {} issue(s) found.",
            diagnostics.len()
        );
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
                println!(
                    "  [{:?}] Line {}: {}",
                    diag.severity,
                    diag.range.start_line + 1,
                    diag.message
                );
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
                    println!(
                        "    Line {}:{}-{}:{} → \"{}\"",
                        edit.start_line + 1,
                        edit.start_col,
                        edit.end_line + 1,
                        edit.end_col,
                        preview.replace('\n', "\\n")
                    );
                }
                println!();
            }

            if apply {
                // Apply fixes to the file
                let mut modified_content = content.clone();
                let lines: Vec<&str> = content.lines().collect();

                // Sort edits by position (reverse order to apply from end to start)
                let mut all_edits: Vec<_> = fixes.iter().flat_map(|f| f.edits.iter()).collect();
                all_edits.sort_by_key(|e| std::cmp::Reverse((e.start_line, e.start_col)));

                // Apply edits (this is simplified - a robust impl would handle overlaps)
                for edit in all_edits {
                    let start_offset = lines
                        .iter()
                        .take(edit.start_line as usize)
                        .map(|l| l.len() + 1)
                        .sum::<usize>()
                        + edit.start_col as usize;
                    let end_offset = lines
                        .iter()
                        .take(edit.end_line as usize)
                        .map(|l| l.len() + 1)
                        .sum::<usize>()
                        + edit.end_col as usize;

                    if start_offset <= modified_content.len()
                        && end_offset <= modified_content.len()
                    {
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
