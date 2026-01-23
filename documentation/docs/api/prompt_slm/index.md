# prompt_slm

The `prompt_slm` crate provides AI-powered analysis capabilities for PromptDbg. It connects to language models to perform semantic analysis of prompt files, including IR generation, linting, breakpoint suggestions, test generation, and fix suggestions.

## Overview

This crate provides:

- **Analysis Provider Trait** -- Abstraction for AI analysis operations
- **Analysis Client** -- Concrete implementation connecting to LLM providers
- **Suggested Fixes** -- Code actions generated from diagnostic analysis
- **Analysis Prompts** -- Internal prompt engineering for consistent analysis

## Public API

| Item | Kind | Description | Documentation |
|------|------|-------------|---------------|
| `AnalysisProvider` | Trait | Defines the analysis interface | [analysis-provider.md](analysis-provider.md) |
| `AnalysisClient` | Struct | LLM-backed implementation | [analysis-client.md](analysis-client.md) |
| `AnalysisError` | Enum | Error types for analysis operations | [analysis-client.md](analysis-client.md#analysiserror) |
| `SuggestedFix` | Struct | A code fix suggestion | [suggested-fix.md](suggested-fix.md) |
| `TextEdit` | Struct | A single text edit operation | [suggested-fix.md](suggested-fix.md#textedit) |
| Prompts | Internal | Analysis prompt templates | [prompts.md](prompts.md) |

## Quick Example

```rust
use prompt_slm::{AnalysisClient, AnalysisProvider};
use prompt_ir::{AnalysisConfig, ProviderKind};

// Configure the analysis client
let config = AnalysisConfig {
    provider: ProviderKind::Anthropic,
    model: Some("claude-sonnet-4-20250514".to_string()),
    api_key: None,
    api_key_env: Some("ANTHROPIC_API_KEY".to_string()),
    endpoint: None,
    temperature: 0.1,
    timeout_ms: Some(30000),
};

// Create the client
let client = AnalysisClient::new(config)?;

// Generate IR from prompt content
let ir = client.generate_ir("file:///prompt.txt", prompt_content).await?;

// Lint the prompt
let diagnostics = client.lint(&ir).await?;

// Suggest breakpoints
let breakpoints = client.suggest_breakpoints(&ir).await?;

// Generate test cases
let tests = client.generate_tests(&ir).await?;

// Get fix suggestions for a diagnostic
let fixes = client.suggest_fixes(&ir, &diagnostics).await?;
```

## Architecture

```
AnalysisClient
    |
    | (implements)
    v
AnalysisProvider trait
    |
    | (uses)
    v
Internal Prompts -----> LLM Provider
    |                        |
    v                        v
Structured Output     JSON Response
    |
    v
prompt_ir types (PromptIR, diagnostics, etc.)
```

## Dependencies

- `prompt_ir` -- For `PromptIR`, `AnalysisConfig`, `PromptDiagnostic`, and other shared types
- `serde` / `serde_json` -- For structured LLM response parsing
- `reqwest` -- For HTTP communication with LLM providers
- `tokio` -- For async runtime support
