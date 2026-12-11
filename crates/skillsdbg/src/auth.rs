//! The optional AgentSkillsPro account. Only `share` needs it; everything
//! else works offline.
//!
//! Credentials are looked up in this order:
//! 1. `SKILLSDBG_API_KEY`, or `ASP_API_KEY` (shared by the AgentSkillsPro tools)
//! 2. `~/.skillsdbg/credentials.json` (written by `skillsdbg login`)
//! 3. an existing pruf login (`~/.pruf/credentials.json`)
//! 4. an existing serum login (`<config dir>/agentskillspro/config.toml`)
//!
//! so one login works across the AgentSkillsPro tools.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Default AgentSkillsPro API.
pub const DEFAULT_ENDPOINT: &str = "https://api.agentskillspro.com";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credentials {
    /// Session or API key (`aspk_…`).
    #[serde(alias = "api_key")]
    pub token: String,
    #[serde(default = "default_endpoint")]
    pub endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    /// Created by `skillsdbg login`, so `skillsdbg logout` revokes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub created_by_login: bool,
}

fn default_endpoint() -> String {
    DEFAULT_ENDPOINT.to_string()
}

/// Where credentials came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Env,
    Skillsdbg,
    Pruf,
    Serum,
}

impl Origin {
    pub fn describe(self) -> &'static str {
        match self {
            Origin::Env => "an API key from the environment",
            Origin::Skillsdbg => "skillsdbg login",
            Origin::Pruf => "your pruf login",
            Origin::Serum => "your serum login",
        }
    }
}

/// The API base URL: `SKILLSDBG_API_URL`, else the saved endpoint, else the default.
pub fn endpoint(saved: Option<&Credentials>) -> String {
    std::env::var("SKILLSDBG_API_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| saved.map(|c| c.endpoint.clone()))
        .unwrap_or_else(default_endpoint)
        .trim_end_matches('/')
        .to_string()
}

/// skillsdbg's state directory: `$SKILLSDBG_HOME`, else `~/.skillsdbg`.
pub fn home() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("SKILLSDBG_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    crate::discover::home_dir()
        .map(|h| h.join(".skillsdbg"))
        .context("couldn't find your home directory; set SKILLSDBG_HOME")
}

pub fn credentials_path() -> Result<PathBuf> {
    Ok(home()?.join("credentials.json"))
}

/// skillsdbg's own saved credentials.
pub fn load_own() -> Option<Credentials> {
    let data = std::fs::read_to_string(credentials_path().ok()?).ok()?;
    serde_json::from_str(&data).ok()
}

/// The credentials to use, and where they came from. A saved or borrowed
/// token is only used for the API it was issued by: pointing
/// `SKILLSDBG_API_URL` somewhere else needs its own key.
pub fn current() -> Option<(Credentials, Origin)> {
    let key = ["SKILLSDBG_API_KEY", "ASP_API_KEY"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|k| !k.is_empty()));
    if let Some(key) = key {
        return Some((
            Credentials {
                token: key,
                endpoint: endpoint(None),
                workspace_id: None,
                created_by_login: false,
            },
            Origin::Env,
        ));
    }
    let target = endpoint(None);
    let same_origin = |c: &Credentials| c.endpoint.trim_end_matches('/') == target;
    if let Some(c) = load_own() {
        let overridden = std::env::var("SKILLSDBG_API_URL").is_ok_and(|v| !v.is_empty());
        if !overridden || same_origin(&c) {
            return Some((c, Origin::Skillsdbg));
        }
        return None;
    }
    if std::env::var_os("SKILLSDBG_HOME").is_some() || target != DEFAULT_ENDPOINT {
        // An isolated home, or another API: don't borrow other tools' logins.
        return None;
    }
    if let Some(c) = pruf().filter(|c| same_origin(c)) {
        return Some((c, Origin::Pruf));
    }
    serum().map(|c| (c, Origin::Serum))
}

/// Refuse to send a token anywhere but HTTPS, or plain HTTP to this
/// machine. The URL is parsed, so `http://localhost:80@example.com` (whose
/// host is example.com) is refused.
pub fn check_transport(base: &str) -> Result<()> {
    let url = reqwest::Url::parse(base).with_context(|| format!("not a URL: {base}"))?;
    anyhow::ensure!(
        url.username().is_empty() && url.password().is_none(),
        "refusing to send credentials to a URL with a user name or password in it: {base}"
    );
    let loopback = matches!(
        url.host(),
        Some(url::Host::Domain("localhost"))
            | Some(url::Host::Ipv4(std::net::Ipv4Addr::LOCALHOST))
            | Some(url::Host::Ipv6(std::net::Ipv6Addr::LOCALHOST))
    );
    anyhow::ensure!(
        url.scheme() == "https" || (url.scheme() == "http" && loopback),
        "refusing to send credentials to {base}: use https (plain http only works for localhost)"
    );
    Ok(())
}

fn pruf() -> Option<Credentials> {
    let dir = std::env::var_os("PRUF_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| crate::discover::home_dir().map(|h| h.join(".pruf")))?;
    let data = std::fs::read_to_string(dir.join("credentials.json")).ok()?;
    let mut c: Credentials = serde_json::from_str(&data).ok()?;
    // Never revoke another tool's key.
    c.created_by_login = false;
    Some(c)
}

fn serum() -> Option<Credentials> {
    let base = std::env::var_os("ASP_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::config_dir().map(|d| d.join("agentskillspro")))?;
    let data = std::fs::read_to_string(base.join("config.toml")).ok()?;
    let value = |key: &str| {
        data.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
        })
    };
    Some(Credentials {
        token: value("token").filter(|t| !t.is_empty())?,
        endpoint: endpoint(None),
        workspace_id: value("workspace_id"),
        created_by_login: false,
    })
}

/// Write credentials readable only by the current user.
pub fn save(creds: &Credentials) -> Result<PathBuf> {
    let path = credentials_path()?;
    let dir = path.parent().expect("credentials path has a parent");
    create_private_dir(dir)?;
    write_private(&path, serde_json::to_string_pretty(creds)?.as_bytes())?;
    Ok(path)
}

/// Remove skillsdbg's saved credentials. Returns whether there were any.
pub fn clear() -> Result<bool> {
    let path = credentials_path()?;
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("couldn't remove {}", path.display())),
    }
}

#[cfg(unix)]
fn create_private_dir(dir: &std::path::Path) -> Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .with_context(|| format!("couldn't create {}", dir.display()))?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}

#[cfg(not(unix))]
fn create_private_dir(dir: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {}", dir.display()))
}

#[cfg(unix)]
fn write_private(path: &std::path::Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        anyhow::bail!(
            "{} is a symlink; refusing to write credentials through it",
            path.display()
        );
    }
    // Write a private temp file next to it, then rename over: an interrupted
    // write never leaves a half-written or world-readable file.
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .with_context(|| format!("couldn't write {}", tmp.display()))?;
    f.write_all(bytes)?;
    f.sync_all()?;
    std::fs::rename(&tmp, path).with_context(|| format!("couldn't write {}", path.display()))?;
    Ok(())
}

#[cfg(not(unix))]
fn write_private(path: &std::path::Path, bytes: &[u8]) -> Result<()> {
    std::fs::write(path, bytes).with_context(|| format!("couldn't write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_rules() {
        assert!(check_transport("https://api.agentskillspro.com").is_ok());
        assert!(check_transport("http://127.0.0.1:47920").is_ok());
        assert!(check_transport("http://localhost").is_ok());
        assert!(check_transport("http://[::1]:8080").is_ok());
        assert!(check_transport("http://example.com").is_err());
        assert!(check_transport("http://localhost:80@example.invalid").is_err());
        assert!(check_transport("https://user:pw@api.example.com").is_err());
        assert!(check_transport("http://localhost.evil.com").is_err());
    }
}
