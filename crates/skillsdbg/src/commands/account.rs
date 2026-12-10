//! `login`, `logout`, `whoami` and `share`: the optional AgentSkillsPro
//! account. Nothing else needs it.

use anstream::{eprintln, println};
use anyhow::{bail, Context, Result};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::api::{Client, DevicePoll};
use crate::auth::{self, Credentials};
use crate::commands::show::Target;
use crate::skills;
use crate::ui::{self, BOLD, CYAN, DIM, GREEN, RESET, YELLOW};

const FREE: &str = "Everything except `share` works without an account.";

pub async fn login(api_key: Option<String>) -> Result<bool> {
    let base = auth::endpoint(auth::load_own().as_ref());
    if let Some(key) = api_key {
        let client = Client::new(&base, Some(key.clone()))?;
        let session = client.session().await?;
        return save(&base, key, &session, false);
    }

    let anon = Client::new(&base, None)?;
    let start = anon.device_start().await?;
    println!("\nTo connect skillsdbg to your AgentSkillsPro account, open:\n");
    println!("  {CYAN}{}{RESET}\n", start.verification_uri);
    println!("and enter the code  {BOLD}{}{RESET}\n", start.user_code);
    eprintln!("{DIM}Waiting for approval (Ctrl-C to cancel)…{RESET}");

    let deadline = Instant::now() + Duration::from_secs(start.expires_in);
    let mut interval = Duration::from_secs(start.interval.max(1));
    loop {
        if Instant::now() >= deadline {
            bail!("the code expired before it was approved; run `skillsdbg login` again");
        }
        tokio::time::sleep(interval).await;
        match anon.device_poll(&start.device_code).await? {
            DevicePoll::Granted {
                token,
                workspace_id,
            } => {
                let client = Client::new(&base, Some(token.clone()))?;
                let session = client
                    .session()
                    .await
                    .unwrap_or_else(|_| serde_json::json!({ "workspace_id": workspace_id }));
                return save(&base, token, &session, true);
            }
            DevicePoll::Pending => {}
            DevicePoll::SlowDown => interval += Duration::from_secs(5),
            DevicePoll::Denied => bail!("the login was denied"),
            DevicePoll::Expired => bail!("the code expired; run `skillsdbg login` again"),
        }
    }
}

fn save(
    base: &str,
    token: String,
    session: &serde_json::Value,
    created_by_login: bool,
) -> Result<bool> {
    let workspace = session["workspace_id"].as_str().map(String::from);
    let path = auth::save(&Credentials {
        token,
        endpoint: base.to_string(),
        workspace_id: workspace.clone(),
        created_by_login,
    })?;
    let who = session["email"]
        .as_str()
        .map(String::from)
        .or(workspace)
        .unwrap_or_else(|| "your workspace".into());
    println!(
        "{GREEN}✓{RESET} Logged in as {who}. Credentials saved to {}",
        path.display()
    );
    Ok(true)
}

pub async fn logout() -> Result<bool> {
    let Some(creds) = auth::load_own() else {
        match auth::current() {
            Some((_, origin)) => println!(
                "skillsdbg has no login of its own; it's using {}. Log out there to disconnect.",
                origin.describe()
            ),
            None => println!("Not logged in."),
        }
        return Ok(true);
    };
    let client = Client::new(&creds.endpoint, Some(creds.token.clone()))?;
    let outcome = match client.session().await {
        Ok(s) => match (s["principal"].as_str(), s["session_id"].as_str()) {
            (Some("api_key"), Some(id)) if creds.created_by_login => client
                .revoke_key(id)
                .await
                .map(|_| "The key skillsdbg created at login is revoked."),
            (Some("api_key"), _) => Ok("The API key you gave skillsdbg still works elsewhere; revoke it in the console if it leaked."),
            _ => client.logout().await.map(|_| ""),
        },
        Err(e) => Err(e),
    };
    auth::clear()?;
    match outcome {
        Ok(note) => println!("Logged out. {note}"),
        Err(_) => println!(
            "Logged out locally, but AgentSkillsPro couldn't be reached to revoke the key. Revoke it in the console."
        ),
    }
    println!("{DIM}{FREE}{RESET}");
    Ok(true)
}

pub async fn whoami() -> Result<bool> {
    let Some((creds, origin)) = auth::current() else {
        println!("Not logged in. {FREE}");
        println!("Log in to share traces: {BOLD}skillsdbg login{RESET}");
        return Ok(false);
    };
    let client = Client::new(&auth::endpoint(Some(&creds)), Some(creds.token))?;
    let s = client.session().await?;
    let who = s["email"]
        .as_str()
        .or_else(|| s["workspace_id"].as_str())
        .unwrap_or("your workspace");
    println!(
        "Logged in as {BOLD}{who}{RESET} {DIM}(via {}, {}){RESET}",
        origin.describe(),
        client.base()
    );
    Ok(true)
}

pub async fn share(t: Target, yes: bool, dry_run: bool, from: Option<PathBuf>) -> Result<bool> {
    let creds = auth::current();
    if creds.is_none() && !dry_run {
        bail!(
            "sharing needs a free AgentSkillsPro account: run `skillsdbg login` (or set SKILLSDBG_API_KEY).\n  To see exactly what would be uploaded: skillsdbg share --dry-run …"
        );
    }
    // Share a saved run as-is, or make a fresh one.
    let (mut value, name, display) = match &from {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("couldn't read {}", path.display()))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .with_context(|| format!("{} isn't JSON", path.display()))?;
            let format = value["format"].as_str().unwrap_or_default();
            if format != skillsdbg_core::trace::FORMAT {
                bail!(
                    "{} isn't a {} trace (format: {format:?}); save one with `skillsdbg show <skill> --json > run.json`",
                    path.display(),
                    skillsdbg_core::trace::FORMAT
                );
            }
            let name = value["skill"]["name"]
                .as_str()
                .unwrap_or("skill")
                .to_string();
            (value, name, path.display().to_string())
        }
        None => {
            let l = skills::resolve(t.skill.as_deref())?;
            let args = t.args();
            let trace = l.trace(&args, t.opts(), &mut |_: &str| true);
            (
                serde_json::to_value(&trace)?,
                l.name.clone(),
                l.display.clone(),
            )
        }
    };
    // The whole request body, masked as one object: what --dry-run prints
    // is byte for byte what gets uploaded.
    let mut masked = skillsdbg_core::trace::redact_trace(&mut value);
    let mut envelope = serde_json::json!({
        "trace": value,
        "skill_name": name,
        "client": format!("skillsdbg/{}", env!("CARGO_PKG_VERSION")),
    });
    masked += skillsdbg_core::trace::redact_value(&mut envelope["skill_name"]);
    let name = envelope["skill_name"]
        .as_str()
        .unwrap_or("skill")
        .to_string();
    let trace = TraceSummary::of(&envelope["trace"]);
    if dry_run {
        println!("{}", serde_json::to_string_pretty(&envelope)?);
        return Ok(true);
    }
    let (creds, origin) = creds.expect("checked above");
    let size = serde_json::to_vec(&envelope)?.len();

    let shown_args = envelope["trace"]["invocation"]["args"]
        .as_str()
        .unwrap_or_default();
    println!(
        "{BOLD}Sharing /{name}{}{RESET} {DIM}· {display}{RESET}",
        if shown_args.is_empty() {
            String::new()
        } else {
            format!(" {shown_args}")
        },
    );
    println!("  What the link will show:");
    println!(
        "   · the skill's name and description, and what the model reads (~{} tokens)",
        ui::tokens(trace.tokens)
    );
    if trace.commands > 0 {
        let n = trace.commands;
        println!(
            "   · {} and {}",
            ui::plural(n, "command", "commands"),
            match (trace.executed, n) {
                (true, 1) => "its output",
                (true, _) => "their output",
                (false, 1) => "that it was not run",
                (false, _) => "that they were not run",
            }
        );
    }
    println!(
        "   · {} and the file list",
        ui::plural(trace.findings, "finding", "findings")
    );
    if masked > 0 {
        println!(
            "  {YELLOW}Masked {} that looked like a secret.{RESET}",
            ui::plural(masked, "value", "values")
        );
    }
    println!(
        "  {DIM}Uploads {} KB to {} using {}. Anyone with the link can view it for 90 days.{RESET}",
        size.div_ceil(1024),
        auth::endpoint(Some(&creds)),
        origin.describe()
    );
    println!("  {DIM}Masking is best-effort; --dry-run prints exactly what would be sent.{RESET}");
    if !yes {
        if !ui::interactive() {
            bail!("pass --yes to share without being asked");
        }
        if !ui::confirm("Upload and create the link?", true) {
            println!("Not shared.");
            return Ok(true);
        }
    }

    let client = Client::new(&auth::endpoint(Some(&creds)), Some(creds.token))?;
    let shared = client.share(&envelope).await?;
    println!("\n{GREEN}✓{RESET} {BOLD}{}{RESET}", shared.url);

    if let Some(exp) = shared.expires_at {
        println!("  {DIM}id {} · expires {exp}{RESET}", shared.id);
    }
    Ok(true)
}

/// The parts of a (redacted) trace the confirmation describes.
struct TraceSummary {
    tokens: usize,
    commands: usize,
    executed: bool,
    findings: usize,
}

impl TraceSummary {
    fn of(v: &serde_json::Value) -> Self {
        let len = |k: &str| v[k].as_array().map_or(0, Vec::len);
        Self {
            tokens: v["output"]["tokens"].as_u64().unwrap_or(0) as usize,
            commands: len("commands"),
            executed: v["invocation"]["executed"].as_bool().unwrap_or(false),
            findings: len("diagnostics"),
        }
    }
}
