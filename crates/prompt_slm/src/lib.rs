//! LLM-powered analysis for PromptDbg.
//!
//! This crate provides:
//! - IR generation from prompt files
//! - Linting and diagnostics
//! - Breakpoint suggestions
//! - Test case generation
//!
//! The "SLM" name refers to the analysis role, not necessarily a small model.
//! Any LLM provider can be used with specialized prompts.

use async_trait::async_trait;
use prompt_ir::{GeneratedTestCase, PromptDiagnostic, PromptIR, SuggestedBreakpoint};
use thiserror::Error;

pub mod client;
pub mod prompts;

pub use client::AnalysisClient;

#[derive(Error, Debug)]
pub enum AnalysisError {
    #[error("Failed to connect to analysis provider: {0}")]
    ConnectionError(String),

    #[error("Failed to parse analysis response: {0}")]
    ParseError(String),

    #[error("Analysis request timed out")]
    Timeout,

    #[error("Analysis provider error: {0}")]
    ProviderError(String),

    #[error("Invalid configuration: {0}")]
    ConfigError(String),
}

/// Result type for analysis operations.
pub type AnalysisResult<T> = Result<T, AnalysisError>;

/// Trait for analysis providers.
#[async_trait]
pub trait AnalysisProvider: Send + Sync {
    /// Generate IR from prompt content.
    async fn generate_ir(&self, content: &str, uri: &str, version: i32) -> AnalysisResult<PromptIR>;

    /// Lint prompt content and return diagnostics.
    async fn lint(&self, content: &str, ir: &PromptIR) -> AnalysisResult<Vec<PromptDiagnostic>>;

    /// Suggest breakpoint locations.
    async fn suggest_breakpoints(
        &self,
        content: &str,
        ir: &PromptIR,
    ) -> AnalysisResult<Vec<SuggestedBreakpoint>>;

    /// Generate test cases for a specific node.
    async fn generate_tests(
        &self,
        content: &str,
        ir: &PromptIR,
        target_node_id: &str,
    ) -> AnalysisResult<Vec<GeneratedTestCase>>;
}
