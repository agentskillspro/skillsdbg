//! `skillsdbg run`: send the rendered skill to a model and see what it does
//! with it. Uses your own provider key (OpenAI, Anthropic, Ollama, ...).

use anstream::{eprintln, println};
use anyhow::{bail, Context, Result};
use std::time::Instant;

use skillsdbg_core::spec;
use skillsdbg_core::trace::ModelRun;

use crate::commands::show::{self, Target};
use crate::skills;
use crate::ui::{self, BOLD, DIM, RESET};

pub async fn run(
    t: Target,
    prompt: Option<String>,
    model: Option<String>,
    json: bool,
) -> Result<bool> {
    // A typo in an explicit choice must not fall back to another provider.
    if let Ok(choice) = std::env::var("SKILLSDBG_PROVIDER") {
        let known = [
            "local",
            "ollama",
            "openai",
            "anthropic",
            "custom",
            "custom_http",
        ];
        if !choice.trim().is_empty() && !known.contains(&choice.trim().to_lowercase().as_str()) {
            bail!(
                "SKILLSDBG_PROVIDER={choice} isn't a provider; use one of: {}",
                known.join(", ")
            );
        }
    }
    let Some(mut provider) = skillsdbg_config::auto_detect_provider() else {
        bail!(
            "no model provider configured. Set one of ANTHROPIC_API_KEY, OPENAI_API_KEY, or SKILLSDBG_PROVIDER=local (Ollama).\n  To see what the model would get without calling one: skillsdbg show"
        );
    };
    if let Some(m) = model {
        provider.model = m;
    }
    if provider.provider == skillsdbg_ir::ProviderKind::CustomHttp
        && (provider.endpoint.is_none() || provider.model.is_empty())
    {
        bail!("SKILLSDBG_PROVIDER=custom needs SKILLSDBG_ENDPOINT (an OpenAI-compatible chat completions URL) and SKILLSDBG_MODEL");
    }
    // A skill run can take minutes on a thinking model.
    provider.timeout_ms = provider.timeout_ms.max(600_000);

    let l = skills::resolve(t.skill.as_deref())?;
    let args = t.args();
    let rendering = l.render_full(&args, t.opts(), &mut |_: &str| true);
    let rendered = &rendering.rendered;

    if let Some(why) = &rendered.aborted {
        if !json {
            show::header(&l, &args, rendered, t.exec);
        }
        bail!("not sent: the agent would abort this skill ({why})");
    }

    // A user request first (as when the model picks the skill itself), then
    // the skill's content, the way it lands in the conversation.
    let message = match &prompt {
        Some(p) => format!(
            "{p}\n\n<skill name=\"{}\">\n{}\n</skill>",
            l.name, rendered.output
        ),
        None => rendered.output.clone(),
    };

    if !json {
        show::header(&l, &args, rendered, t.exec);
        eprintln!(
            "{DIM}Sending ~{} tokens to {} {}…{RESET}",
            ui::tokens(spec::tokens(&message)),
            provider.provider,
            provider.model
        );
    }
    let client = skillsdbg_runtime::provider::create_client(&provider)
        .context("couldn't set up the model provider")?;
    let started = Instant::now();
    let answer = client.complete(&message).await?;
    let ms = started.elapsed().as_millis() as u64;

    if json {
        let mut trace = l.to_trace(rendering);
        trace.model = Some(ModelRun {
            provider: provider.provider.to_string(),
            model: provider.model.clone(),
            prompt,
            answer,
            ms,
        });
        println!("{}", serde_json::to_string_pretty(&trace)?);
        return Ok(true);
    }
    println!("{}", ui::rule());
    println!(
        "{BOLD}{} answered{RESET} {DIM}in {:.1}s{RESET}\n",
        provider.model,
        ms as f64 / 1000.0
    );
    println!("{}", answer.trim_end());
    println!("{}", ui::rule());
    ui::next(&[
        (
            "See what it was given:".into(),
            format!("skillsdbg show {} {args}", l.name)
                .trim_end()
                .to_string(),
        ),
        (
            "Share this run with a link:".into(),
            format!("skillsdbg share {} {args}", l.name)
                .trim_end()
                .to_string(),
        ),
    ]);
    Ok(true)
}
