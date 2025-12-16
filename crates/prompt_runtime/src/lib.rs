//! LLM execution and trace instrumentation for PromptDbg.
//!
//! This crate handles:
//! - Template evaluation
//! - LLM provider communication
//! - Trace collection and breakpoint handling

use async_trait::async_trait;
use prompt_ir::{PromptIR, PromptTrace, ProviderConfig, TraceStep, TraceStepKind};
use prompt_template::RenderResult;
use serde_json::Value;
use thiserror::Error;

pub mod provider;

pub use provider::ProviderClient;

#[derive(Error, Debug)]
pub enum RuntimeError {
    #[error("Template error: {0}")]
    TemplateError(#[from] prompt_template::TemplateError),

    #[error("Provider error: {0}")]
    ProviderError(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Timeout after {0}ms")]
    Timeout(u64),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

pub type RuntimeResult<T> = Result<T, RuntimeError>;

/// Debug session configuration.
#[derive(Debug, Clone)]
pub struct DebugConfig {
    /// Template context (variables)
    pub context: Value,
    /// Breakpoint node IDs to stop at
    pub breakpoints: Vec<String>,
    /// Whether to run in template-only mode
    pub template_only: bool,
}

impl Default for DebugConfig {
    fn default() -> Self {
        Self {
            context: Value::Object(Default::default()),
            breakpoints: Vec::new(),
            template_only: false,
        }
    }
}

/// Execute a prompt and collect traces.
pub async fn execute(
    content: &str,
    ir: &PromptIR,
    provider_config: &ProviderConfig,
    debug_config: &DebugConfig,
) -> RuntimeResult<PromptTrace> {
    let session_id = generate_session_id();
    let mut trace = PromptTrace::new(&session_id);

    // Step 1: Template evaluation
    trace.add_step(
        TraceStep::new(0, TraceStepKind::Plan)
            .with_explanation("Evaluating template with provided context"),
    );

    let render_result = prompt_template::render(content, &debug_config.context)?;

    trace.add_step(
        TraceStep::new(1, TraceStepKind::Execution)
            .with_explanation("Template rendered successfully")
            .with_partial_answer(&render_result.output),
    );

    // Check for template-only mode
    if debug_config.template_only {
        trace.complete(render_result.output);
        return Ok(trace);
    }

    // Step 2: LLM execution
    let client = provider::create_client(provider_config)?;

    trace.add_step(
        TraceStep::new(2, TraceStepKind::Execution)
            .with_explanation(format!("Sending to {} ({})", provider_config.provider, provider_config.model)),
    );

    let response = client.complete(&render_result.output).await?;

    // Step 3: Collect final trace
    trace.add_step(
        TraceStep::new(3, TraceStepKind::Summary)
            .with_explanation("Execution completed")
            .with_rules_used(ir.rules().iter().map(|r| r.id.clone()).collect()),
    );

    trace.complete(response);
    Ok(trace)
}

/// Execute template only (no LLM call).
pub fn execute_template_only(
    content: &str,
    context: &Value,
) -> RuntimeResult<RenderResult> {
    Ok(prompt_template::render(content, context)?)
}

fn generate_session_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    format!("sess_{:x}", timestamp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_template_only_execution() {
        let content = "Hello {{ name }}!";
        let context = json!({ "name": "World" });
        let result = execute_template_only(content, &context).unwrap();
        assert_eq!(result.output, "Hello World!");
    }
}
