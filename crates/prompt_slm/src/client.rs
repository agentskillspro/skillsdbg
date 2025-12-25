//! Analysis client implementation.

use async_trait::async_trait;
use prompt_ir::{
    AnalysisConfig, GeneratedTestCase, PromptDiagnostic, PromptIR, ProviderKind,
    SuggestedBreakpoint,
};
use reqwest::Client;
use serde_json::{json, Value};
use tracing::{debug, error};

use crate::prompts;
use crate::{AnalysisError, AnalysisProvider, AnalysisResult, SuggestedFix};

/// Client for LLM-powered analysis.
pub struct AnalysisClient {
    config: AnalysisConfig,
    http: Client,
}

impl AnalysisClient {
    /// Create a new analysis client.
    pub fn new(config: AnalysisConfig) -> AnalysisResult<Self> {
        let http = Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .map_err(|e| AnalysisError::ConfigError(e.to_string()))?;

        Ok(Self { config, http })
    }

    /// Get the endpoint URL for the configured provider.
    fn endpoint(&self) -> String {
        if let Some(endpoint) = &self.config.endpoint {
            return endpoint.clone();
        }

        match self.config.provider {
            ProviderKind::OpenAI => "https://api.openai.com/v1/chat/completions".to_string(),
            ProviderKind::Anthropic => "https://api.anthropic.com/v1/messages".to_string(),
            ProviderKind::CustomHttp => {
                panic!("CustomHttp requires explicit endpoint")
            }
            ProviderKind::Local => "http://localhost:11434/v1/chat/completions".to_string(),
        }
    }

    /// Resolve the API key from config or environment.
    fn api_key(&self) -> AnalysisResult<String> {
        if let Some(key) = &self.config.api_key {
            return Ok(key.clone());
        }

        if let Some(env_var) = &self.config.api_key_env {
            return std::env::var(env_var)
                .map_err(|_| AnalysisError::ConfigError(format!("API key not found: {}", env_var)));
        }

        Err(AnalysisError::ConfigError("No API key configured".to_string()))
    }

    /// Make a completion request to the LLM.
    async fn complete(&self, prompt: &str) -> AnalysisResult<String> {
        let api_key = self.api_key()?;
        let endpoint = self.endpoint();

        debug!("Making analysis request to {}", endpoint);

        let request_body = match self.config.provider {
            ProviderKind::Anthropic => json!({
                "model": &self.config.model,
                "max_tokens": 4096,
                "temperature": self.config.temperature,
                "messages": [{"role": "user", "content": prompt}]
            }),
            _ => json!({
                "model": &self.config.model,
                "temperature": self.config.temperature,
                "messages": [{"role": "user", "content": prompt}]
            }),
        };

        let mut request = self.http.post(&endpoint).json(&request_body);

        // Set auth headers based on provider
        request = match self.config.provider {
            ProviderKind::Anthropic => request
                .header("x-api-key", &api_key)
                .header("anthropic-version", "2023-06-01"),
            _ => request.header("Authorization", format!("Bearer {}", api_key)),
        };

        let response = request
            .send()
            .await
            .map_err(|e| AnalysisError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            error!("Analysis request failed: {} - {}", status, body);
            return Err(AnalysisError::ProviderError(format!(
                "HTTP {}: {}",
                status, body
            )));
        }

        let response_json: Value = response
            .json()
            .await
            .map_err(|e| AnalysisError::ParseError(e.to_string()))?;

        // Extract content based on provider response format
        let content = match self.config.provider {
            ProviderKind::Anthropic => response_json["content"][0]["text"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            _ => response_json["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string(),
        };

        Ok(content)
    }

    /// Parse JSON from LLM response, handling markdown code blocks.
    fn parse_json_response<T: serde::de::DeserializeOwned>(
        &self,
        response: &str,
    ) -> AnalysisResult<T> {
        // Strip markdown code blocks if present
        let json_str = response
            .trim()
            .strip_prefix("```json")
            .unwrap_or(response)
            .strip_prefix("```")
            .unwrap_or(response)
            .strip_suffix("```")
            .unwrap_or(response)
            .trim();

        serde_json::from_str(json_str).map_err(|e| {
            AnalysisError::ParseError(format!("Failed to parse JSON: {} - {}", e, json_str))
        })
    }
}

#[async_trait]
impl AnalysisProvider for AnalysisClient {
    async fn generate_ir(&self, content: &str, uri: &str, version: i32) -> AnalysisResult<PromptIR> {
        let prompt = prompts::ir_generation_prompt(content);
        let response = self.complete(&prompt).await?;

        #[derive(serde::Deserialize)]
        struct IrResponse {
            nodes: Vec<prompt_ir::IRNode>,
            meta: Option<prompt_ir::IRMeta>,
        }

        let parsed: IrResponse = self.parse_json_response(&response)?;

        Ok(PromptIR {
            uri: uri.to_string(),
            version,
            nodes: parsed.nodes,
            meta: parsed.meta,
        })
    }

    async fn lint(&self, content: &str, ir: &PromptIR) -> AnalysisResult<Vec<PromptDiagnostic>> {
        let ir_json = serde_json::to_string(ir)
            .map_err(|e| AnalysisError::ParseError(e.to_string()))?;
        let prompt = prompts::lint_prompt(content, &ir_json);
        let response = self.complete(&prompt).await?;

        #[derive(serde::Deserialize)]
        struct LintResponse {
            diagnostics: Vec<PromptDiagnostic>,
        }

        let parsed: LintResponse = self.parse_json_response(&response)?;
        Ok(parsed.diagnostics)
    }

    async fn suggest_breakpoints(
        &self,
        content: &str,
        ir: &PromptIR,
    ) -> AnalysisResult<Vec<SuggestedBreakpoint>> {
        let ir_json = serde_json::to_string(ir)
            .map_err(|e| AnalysisError::ParseError(e.to_string()))?;
        let prompt = prompts::suggest_breakpoints_prompt(content, &ir_json);
        let response = self.complete(&prompt).await?;

        #[derive(serde::Deserialize)]
        struct BreakpointResponse {
            suggestions: Vec<SuggestedBreakpoint>,
        }

        let parsed: BreakpointResponse = self.parse_json_response(&response)?;
        Ok(parsed.suggestions)
    }

    async fn generate_tests(
        &self,
        content: &str,
        ir: &PromptIR,
        target_node_id: &str,
    ) -> AnalysisResult<Vec<GeneratedTestCase>> {
        let ir_json = serde_json::to_string(ir)
            .map_err(|e| AnalysisError::ParseError(e.to_string()))?;

        let target_node = ir
            .find_node(target_node_id)
            .ok_or_else(|| AnalysisError::ConfigError(format!("Node not found: {}", target_node_id)))?;

        let node_json = serde_json::to_string(target_node)
            .map_err(|e| AnalysisError::ParseError(e.to_string()))?;

        let prompt = prompts::generate_tests_prompt(content, &node_json, &ir_json);
        let response = self.complete(&prompt).await?;

        #[derive(serde::Deserialize)]
        struct TestResponse {
            tests: Vec<GeneratedTestCase>,
        }

        let parsed: TestResponse = self.parse_json_response(&response)?;
        Ok(parsed.tests)
    }

    async fn suggest_fixes(
        &self,
        content: &str,
        diagnostics: &[PromptDiagnostic],
    ) -> AnalysisResult<Vec<SuggestedFix>> {
        if diagnostics.is_empty() {
            return Ok(Vec::new());
        }

        let diagnostics_json = serde_json::to_string(diagnostics)
            .map_err(|e| AnalysisError::ParseError(e.to_string()))?;

        let prompt = prompts::suggest_fixes_prompt(content, &diagnostics_json);
        let response = self.complete(&prompt).await?;

        #[derive(serde::Deserialize)]
        struct FixResponse {
            fixes: Vec<SuggestedFix>,
        }

        let parsed: FixResponse = self.parse_json_response(&response)?;
        Ok(parsed.fixes)
    }
}
