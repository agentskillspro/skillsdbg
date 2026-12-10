//! Client for the optional AgentSkillsPro API. Only the account commands
//! (`login`, `logout`, `whoami`, `share`) use the network.

use anyhow::Result;
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error(
        "not logged in, or the login expired. Run `skillsdbg login` (or set SKILLSDBG_API_KEY)"
    )]
    Unauthorized,
    #[error("sharing is rate-limited for your workspace; try again later")]
    RateLimited,
    #[error(
        "the trace is too large to share (limit 512 KB); try without --exec, or trim the skill"
    )]
    TooLarge,
    #[error("this AgentSkillsPro server doesn't support skillsdbg sharing yet")]
    Unsupported,
    #[error("AgentSkillsPro returned {status}: {message}")]
    Server { status: u16, message: String },
    #[error("couldn't reach AgentSkillsPro at {base}: {source}")]
    Network {
        base: String,
        #[source]
        source: reqwest::Error,
    },
}

/// `POST /v1/auth/device/start`.
#[derive(Debug, Deserialize)]
pub struct DeviceStart {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default = "five")]
    pub interval: u64,
    #[serde(default = "ten_minutes")]
    pub expires_in: u64,
}

fn five() -> u64 {
    5
}
fn ten_minutes() -> u64 {
    600
}

pub enum DevicePoll {
    Granted {
        token: String,
        workspace_id: Option<String>,
    },
    Pending,
    SlowDown,
    Denied,
    Expired,
}

/// `POST /v1/skillsdbg/traces`.
#[derive(Debug, Deserialize)]
pub struct Shared {
    pub id: String,
    pub url: String,
    #[serde(default)]
    pub expires_at: Option<String>,
}

pub struct Client {
    base: String,
    token: Option<String>,
    http: reqwest::Client,
}

impl Client {
    pub fn new(base: &str, token: Option<String>) -> Result<Self> {
        if token.is_some() {
            crate::auth::check_transport(base)?;
        }
        let http = reqwest::Client::builder()
            .user_agent(format!(
                "skillsdbg/{} ({}-{})",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH
            ))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self {
            base: base.trim_end_matches('/').to_string(),
            token,
            http,
        })
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let r = self.http.request(method, format!("{}{path}", self.base));
        match &self.token {
            Some(t) => r.bearer_auth(t),
            None => r,
        }
    }

    async fn send(&self, req: reqwest::RequestBuilder) -> Result<(u16, Value), ApiError> {
        // The API scales to zero: retry a cold start once or twice.
        let mut attempt = 0;
        loop {
            let resp = req
                .try_clone()
                .expect("requests have no streaming bodies")
                .send()
                .await;
            match resp {
                Ok(r) if matches!(r.status().as_u16(), 502..=504) && attempt < 2 => {}
                Ok(r) => {
                    let status = r.status().as_u16();
                    let body = r.text().await.unwrap_or_default();
                    let json = serde_json::from_str(&body).unwrap_or(Value::Null);
                    return Ok((status, json));
                }
                Err(e) if e.is_connect() && attempt < 2 => {}
                Err(source) => {
                    return Err(ApiError::Network {
                        base: self.base.clone(),
                        source,
                    })
                }
            }
            attempt += 1;
            tokio::time::sleep(Duration::from_millis(800 * (1 << attempt))).await;
        }
    }

    fn check(status: u16, body: &Value) -> Result<(), ApiError> {
        match status {
            200..=299 => Ok(()),
            401 => Err(ApiError::Unauthorized),
            404 | 501 => Err(ApiError::Unsupported),
            413 => Err(ApiError::TooLarge),
            429 => Err(ApiError::RateLimited),
            _ => Err(ApiError::Server {
                status,
                message: body["error"]
                    .as_str()
                    .unwrap_or("unexpected response")
                    .to_string(),
            }),
        }
    }

    /// `GET /v1/auth/session`: who this token belongs to.
    pub async fn session(&self) -> Result<Value, ApiError> {
        let (s, body) = self
            .send(self.request(reqwest::Method::GET, "/v1/auth/session"))
            .await?;
        if s == 404 {
            return Err(ApiError::Unauthorized);
        }
        Self::check(s, &body)?;
        Ok(body)
    }

    pub async fn device_start(&self) -> Result<DeviceStart, ApiError> {
        let (s, body) = self
            .send(
                self.request(reqwest::Method::POST, "/v1/auth/device/start")
                    .json(&serde_json::json!({ "client": "skillsdbg" })),
            )
            .await?;
        Self::check(s, &body)?;
        serde_json::from_value(body).map_err(|e| ApiError::Server {
            status: s,
            message: e.to_string(),
        })
    }

    pub async fn device_poll(&self, device_code: &str) -> Result<DevicePoll, ApiError> {
        let (s, body) = self
            .send(
                self.request(reqwest::Method::POST, "/v1/auth/device/poll")
                    .json(&serde_json::json!({ "device_code": device_code })),
            )
            .await?;
        Ok(match s {
            200 => DevicePoll::Granted {
                token: body["token"].as_str().unwrap_or_default().to_string(),
                workspace_id: body["workspace_id"].as_str().map(String::from),
            },
            428 => DevicePoll::Pending,
            429 => DevicePoll::SlowDown,
            403 => DevicePoll::Denied,
            410 => DevicePoll::Expired,
            _ => {
                Self::check(s, &body)?;
                DevicePoll::Pending
            }
        })
    }

    pub async fn revoke_key(&self, id: &str) -> Result<(), ApiError> {
        let (s, body) = self
            .send(self.request(reqwest::Method::DELETE, &format!("/v1/auth/keys/{id}")))
            .await?;
        Self::check(s, &body)
    }

    pub async fn logout(&self) -> Result<(), ApiError> {
        let (s, body) = self
            .send(self.request(reqwest::Method::POST, "/v1/auth/logout"))
            .await?;
        if s == 404 {
            return Ok(());
        }
        Self::check(s, &body)
    }

    /// Upload a trace; returns its link.
    /// Upload an already-masked `{trace, skill_name, client}` body as is.
    pub async fn share(&self, envelope: &Value) -> Result<Shared, ApiError> {
        let (s, body) = self
            .send(
                self.request(reqwest::Method::POST, "/v1/skillsdbg/traces")
                    .json(envelope),
            )
            .await?;
        Self::check(s, &body)?;
        serde_json::from_value(body).map_err(|e| ApiError::Server {
            status: s,
            message: e.to_string(),
        })
    }
}
