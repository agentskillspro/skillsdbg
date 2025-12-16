//! Provider client implementations.

use async_trait::async_trait;
use prompt_ir::{ProviderConfig, ProviderKind};
use reqwest::Client;
use serde_json::{json, Value};

use crate::{RuntimeError, RuntimeResult};

/// Trait for LLM provider clients.
#[async_trait]
pub trait ProviderClient: Send + Sync {
    /// Send a completion request.
    async fn complete(&self, prompt: &str) -> RuntimeResult<String>;

    /// Check if streaming is supported.
    fn supports_streaming(&self) -> bool {
        false
    }
}

/// Create a provider client from configuration.
pub fn create_client(config: &ProviderConfig) -> RuntimeResult<Box<dyn ProviderClient>> {
    match config.provider {
        ProviderKind::OpenAI => Ok(Box::new(OpenAIClient::new(config)?)),
        ProviderKind::Anthropic => Ok(Box::new(AnthropicClient::new(config)?)),
        ProviderKind::CustomHttp => Ok(Box::new(CustomHttpClient::new(config)?)),
        ProviderKind::Local => Ok(Box::new(LocalClient::new(config)?)),
    }
}

/// OpenAI provider client.
pub struct OpenAIClient {
    http: Client,
    model: String,
    api_key: String,
    endpoint: String,
    timeout_ms: u64,
}

impl OpenAIClient {
    pub fn new(config: &ProviderConfig) -> RuntimeResult<Self> {
        let api_key = resolve_api_key(config)?;
        let http = Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .map_err(|e| RuntimeError::ConfigError(e.to_string()))?;

        Ok(Self {
            http,
            model: config.model.clone(),
            api_key,
            endpoint: config
                .endpoint
                .clone()
                .unwrap_or_else(|| "https://api.openai.com/v1/chat/completions".to_string()),
            timeout_ms: config.timeout_ms,
        })
    }
}

#[async_trait]
impl ProviderClient for OpenAIClient {
    async fn complete(&self, prompt: &str) -> RuntimeResult<String> {
        let body = json!({
            "model": &self.model,
            "messages": [{"role": "user", "content": prompt}]
        });

        let response = self
            .http
            .post(&self.endpoint)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| RuntimeError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(RuntimeError::ProviderError(format!("HTTP {}: {}", status, body)));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| RuntimeError::ProviderError(e.to_string()))?;

        json["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| RuntimeError::ProviderError("Invalid response format".to_string()))
    }
}

/// Anthropic provider client.
pub struct AnthropicClient {
    http: Client,
    model: String,
    api_key: String,
    endpoint: String,
}

impl AnthropicClient {
    pub fn new(config: &ProviderConfig) -> RuntimeResult<Self> {
        let api_key = resolve_api_key(config)?;
        let http = Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .map_err(|e| RuntimeError::ConfigError(e.to_string()))?;

        Ok(Self {
            http,
            model: config.model.clone(),
            api_key,
            endpoint: config
                .endpoint
                .clone()
                .unwrap_or_else(|| "https://api.anthropic.com/v1/messages".to_string()),
        })
    }
}

#[async_trait]
impl ProviderClient for AnthropicClient {
    async fn complete(&self, prompt: &str) -> RuntimeResult<String> {
        let body = json!({
            "model": &self.model,
            "max_tokens": 4096,
            "messages": [{"role": "user", "content": prompt}]
        });

        let response = self
            .http
            .post(&self.endpoint)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .map_err(|e| RuntimeError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(RuntimeError::ProviderError(format!("HTTP {}: {}", status, body)));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| RuntimeError::ProviderError(e.to_string()))?;

        json["content"][0]["text"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| RuntimeError::ProviderError("Invalid response format".to_string()))
    }
}

/// Custom HTTP provider client (OpenAI-compatible).
pub struct CustomHttpClient {
    http: Client,
    model: String,
    api_key: String,
    endpoint: String,
}

impl CustomHttpClient {
    pub fn new(config: &ProviderConfig) -> RuntimeResult<Self> {
        let api_key = resolve_api_key(config).unwrap_or_default();
        let http = Client::builder()
            .timeout(std::time::Duration::from_millis(config.timeout_ms))
            .build()
            .map_err(|e| RuntimeError::ConfigError(e.to_string()))?;

        let endpoint = config
            .endpoint
            .clone()
            .ok_or_else(|| RuntimeError::ConfigError("CustomHttp requires endpoint".to_string()))?;

        Ok(Self {
            http,
            model: config.model.clone(),
            api_key,
            endpoint,
        })
    }
}

#[async_trait]
impl ProviderClient for CustomHttpClient {
    async fn complete(&self, prompt: &str) -> RuntimeResult<String> {
        let body = json!({
            "model": &self.model,
            "messages": [{"role": "user", "content": prompt}]
        });

        let mut request = self.http.post(&self.endpoint).json(&body);

        if !self.api_key.is_empty() {
            request = request.header("Authorization", format!("Bearer {}", self.api_key));
        }

        let response = request
            .send()
            .await
            .map_err(|e| RuntimeError::ConnectionError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(RuntimeError::ProviderError(format!("HTTP {}: {}", status, body)));
        }

        let json: Value = response
            .json()
            .await
            .map_err(|e| RuntimeError::ProviderError(e.to_string()))?;

        json["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| RuntimeError::ProviderError("Invalid response format".to_string()))
    }
}

/// Local provider client (Ollama, etc.).
pub struct LocalClient {
    inner: CustomHttpClient,
}

impl LocalClient {
    pub fn new(config: &ProviderConfig) -> RuntimeResult<Self> {
        let mut local_config = config.clone();
        if local_config.endpoint.is_none() {
            local_config.endpoint = Some("http://localhost:11434/v1/chat/completions".to_string());
        }
        Ok(Self {
            inner: CustomHttpClient::new(&local_config)?,
        })
    }
}

#[async_trait]
impl ProviderClient for LocalClient {
    async fn complete(&self, prompt: &str) -> RuntimeResult<String> {
        self.inner.complete(prompt).await
    }
}

fn resolve_api_key(config: &ProviderConfig) -> RuntimeResult<String> {
    if let Some(key) = &config.api_key {
        return Ok(key.clone());
    }

    if let Some(env_var) = &config.api_key_env {
        return std::env::var(env_var)
            .map_err(|_| RuntimeError::ConfigError(format!("API key not found: {}", env_var)));
    }

    Err(RuntimeError::ConfigError("No API key configured".to_string()))
}
