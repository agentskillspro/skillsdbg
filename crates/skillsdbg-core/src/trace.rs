//! The `skillsdbg.trace/v1` document: one run of a skill, as JSON. Printed
//! by `--json`, read by the editor extension, and uploaded by `share`.

use serde::Serialize;

use crate::check::Diagnostic;
use crate::render::{CommandRun, Listing, Rendered, Replacement, Resource};
use crate::spec;

/// The trace format. Additive changes (new fields) keep `v1`; renaming or
/// removing a field, or changing its meaning, makes `v2`. Consumers should
/// check the prefix `skillsdbg.trace/` and ignore unknown fields.
pub const FORMAT: &str = "skillsdbg.trace/v1";

/// SHA-256 of `bytes`, in hex.
pub fn sha256(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Trace {
    pub format: &'static str,
    /// e.g. `skillsdbg 0.1.0`.
    pub tool: String,
    pub skill: SkillInfo,
    pub invocation: InvocationInfo,
    pub listing: Listing,
    pub replacements: Vec<Replacement>,
    pub appended_arguments: bool,
    pub commands: Vec<CommandRun>,
    pub context: Context,
    pub output: Output,
    /// Set when the agent aborts the skill (a command failed, or the
    /// permission check stopped one): the model never sees `output`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aborted: Option<String>,
    pub resources: Vec<Resource>,
    pub diagnostics: Vec<Diagnostic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelRun>,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    /// As shown to the user (relative or `~/…`).
    pub path: String,
    /// `project`, `personal` or `path`.
    pub source: String,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct InvocationInfo {
    /// `/name args`.
    pub command: String,
    pub args: String,
    pub positional: Vec<String>,
    pub session_id: String,
    /// Whether the !`commands` really ran.
    pub executed: bool,
}

/// Where and how the run happened, so a shared trace explains itself.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Context {
    /// The directory commands ran in (`~/…` when under home).
    pub cwd: String,
    pub shell: crate::exec::Shell,
    pub timeout_secs: u64,
    pub auto_mode: bool,
    /// `linux`, `macos`, `windows`.
    pub platform: &'static str,
    /// Settings files whose permission rules were applied.
    pub permission_sources: Vec<String>,
    /// SHA-256 of the SKILL.md bytes rendered.
    pub source_sha256: String,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Output {
    pub text: String,
    pub chars: usize,
    pub tokens: usize,
}

/// A model's answer to the rendered skill (`skillsdbg run`).
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct ModelRun {
    pub provider: String,
    pub model: String,
    pub prompt: Option<String>,
    pub answer: String,
    pub ms: u64,
}

impl Trace {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        tool: impl Into<String>,
        skill: SkillInfo,
        args: &str,
        session_id: &str,
        executed: bool,
        rendered: Rendered,
        diagnostics: Vec<Diagnostic>,
        context: Context,
    ) -> Self {
        let command = if args.trim().is_empty() {
            format!("/{}", skill.name)
        } else {
            format!("/{} {}", skill.name, args)
        };
        Trace {
            format: FORMAT,
            tool: tool.into(),
            invocation: InvocationInfo {
                command,
                args: args.to_string(),
                positional: rendered.positional,
                session_id: session_id.to_string(),
                executed,
            },
            skill,
            listing: rendered.listing,
            replacements: rendered.replacements,
            appended_arguments: rendered.appended_arguments,
            commands: rendered.commands,
            context,
            output: Output {
                chars: rendered.output.chars().count(),
                tokens: spec::tokens(&rendered.output),
                text: rendered.output,
            },
            aborted: rendered.aborted,
            resources: rendered.resources,
            diagnostics,
            model: None,
        }
    }

    /// The trace as JSON with everything that looks like a credential masked,
    /// in every string field at any depth (so no field can be forgotten).
    /// Returns the value and how many values were masked.
    pub fn redacted(&self) -> (serde_json::Value, usize) {
        let mut value = serde_json::to_value(self).expect("traces serialize");
        let n = redact_trace(&mut value);
        (value, n)
    }
}

/// Mask secrets in every string inside `value` at any depth, object keys
/// included. Returns how many strings changed.
pub fn redact_value(value: &mut serde_json::Value) -> usize {
    use serde_json::Value;
    match value {
        Value::String(s) => {
            let (r, n) = redact(s);
            if n > 0 {
                *s = r;
            }
            n
        }
        Value::Array(items) => items.iter_mut().map(redact_value).sum(),
        Value::Object(map) => {
            let mut n = 0;
            let entries: Vec<(String, Value)> = std::mem::take(map).into_iter().collect();
            for (k, mut v) in entries {
                let (key, kn) = redact(&k);
                n += kn + redact_value(&mut v);
                map.insert(key, v);
            }
            n
        }
        _ => 0,
    }
}

/// Mask a trace document (fresh or loaded from a file). When masking
/// changes the output text, the UTF-16 ranges into it are stale, so they're
/// dropped and the counts recomputed.
pub fn redact_trace(value: &mut serde_json::Value) -> usize {
    let before = value["output"]["text"].as_str().map(String::from);
    let n = redact_value(value);
    let after = value["output"]["text"].as_str().map(String::from);
    if before != after {
        for list in ["commands", "replacements"] {
            if let Some(items) = value[list].as_array_mut() {
                for item in items {
                    if let Some(obj) = item.as_object_mut() {
                        obj.remove("output_range");
                    }
                }
            }
        }
        if let Some(text) = after {
            value["output"]["chars"] = text.chars().count().into();
            value["output"]["tokens"] = spec::tokens(&text).into();
        }
    }
    n
}

/// Prefixes of well-known secret formats.
const SECRET_PREFIXES: &[&str] = &[
    "sk-ant-",
    "sk-proj-",
    "sk-",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xapp-",
    "AKIA",
    "ASIA",
    "AIza",
    "cspk_",
    "csps_",
    "aspk_",
    "asps_",
    "npm_",
    "pypi-",
    "hf_",
    "rk_live_",
    "sk_live_",
    "pk_live_",
    "whsec_",
];

/// Mask likely secrets in `text`: known token prefixes, `Bearer …`, PEM
/// private keys, and `password=`/`token:`-style assignments.
pub fn redact(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut out = String::with_capacity(text.len());

    // PEM blocks first.
    let mut rest = text;
    while let Some(start) = rest.find("-----BEGIN ") {
        let Some(end_rel) = rest[start..].find("-----END ") else {
            break;
        };
        let end = start + end_rel;
        let close = rest[end..]
            .find("-----\n")
            .map(|i| end + i + 5)
            .or_else(|| rest[end + 9..].find("-----").map(|i| end + 9 + i + 5))
            .unwrap_or(rest.len());
        out.push_str(&rest[..start]);
        if rest[start..end].contains("PRIVATE KEY") {
            out.push_str("[redacted private key]");
            count += 1;
        } else {
            out.push_str(&rest[start..close]);
        }
        rest = &rest[close..];
    }
    out.push_str(rest);

    let words: Vec<String> = split_keep(&out);
    let mut result = String::with_capacity(out.len());
    let mut prev_bearer = false;
    let mut prev_secret_key = false;
    for w in words {
        let is_space = w.chars().all(is_separator);
        if is_space {
            result.push_str(&w);
            continue;
        }
        let secret = (prev_bearer && w.len() >= 12)
            || (prev_secret_key && w.len() >= 6)
            || (SECRET_PREFIXES.iter().any(|p| w.starts_with(p))
                && w.len() >= 16
                && w.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
        if secret {
            result.push_str("[redacted]");
            count += 1;
        } else {
            result.push_str(&w);
        }
        prev_bearer = w.eq_ignore_ascii_case("bearer");
        let lw = w.to_ascii_lowercase();
        prev_secret_key = [
            "password",
            "passwd",
            "secret",
            "token",
            "api_key",
            "apikey",
            "api-key",
            "access_key",
            "secret_key",
            "client_secret",
            "auth_token",
            "private_key",
        ]
        .iter()
        .any(|k| lw == *k || lw.ends_with(&format!("_{k}")) || lw.ends_with(&format!("-{k}")));
    }
    (result, count)
}

/// Anything but letters, digits, `-`, `_` and `.` separates words, so a
/// token stuck to punctuation (`#ghp_…`, `key=sk-…`) is still a word.
fn is_separator(c: char) -> bool {
    !(c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Split into alternating runs of "word" and separator characters.
fn split_keep(s: &str) -> Vec<String> {
    let sep = is_separator;
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut cur_sep = None;
    for c in s.chars() {
        let is = sep(c);
        if cur_sep.is_some_and(|s| s != is) {
            out.push(std::mem::take(&mut cur));
        }
        cur_sep = Some(is);
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_common_secrets() {
        let text = "key sk-ant-api03-abcdefghijklmnop and AKIAIOSFODNN7EXAMPLE\nAuthorization: Bearer abcdef123456789xyz\npassword=hunter2hunter\nok words stay";
        let (r, n) = redact(text);
        assert_eq!(n, 4, "{r}");
        assert!(!r.contains("sk-ant-api03"));
        assert!(!r.contains("AKIAIOSFODNN7EXAMPLE"));
        assert!(!r.contains("abcdef123456789xyz"));
        assert!(!r.contains("hunter2hunter"));
        assert!(r.contains("ok words stay"));
        assert!(r.contains("Authorization: Bearer [redacted]"));
    }

    #[test]
    fn redacts_private_keys_but_not_certs() {
        let text = "a\n-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----\nb\n-----BEGIN CERTIFICATE-----\nxyz\n-----END CERTIFICATE-----\n";
        let (r, n) = redact(text);
        assert_eq!(n, 1);
        assert!(r.contains("[redacted private key]"));
        assert!(r.contains("BEGIN CERTIFICATE"));
        assert!(r.starts_with("a\n") && r.contains("\nb\n"));
    }

    #[test]
    fn redacts_every_field() {
        let mut v = serde_json::json!({
            "a": "token sk-ant-api03-abcdefghijklmnopqrst",
            "nested": {"list": ["ghp_abcdefghijklmnopqrstuvwxyz0123456789", "fine"]},
            "n": 3
        });
        assert_eq!(redact_value(&mut v), 2);
        let text = v.to_string();
        assert!(
            !text.contains("sk-ant-api03") && !text.contains("ghp_abc"),
            "{text}"
        );
        assert!(text.contains("fine"));
    }

    #[test]
    fn masking_drops_stale_ranges_and_recounts() {
        use crate::render::{render, Invocation};
        let skill = crate::parse("---\nname: a\ndescription: d\n---\nKey: $0 then $1\n");
        let inv = Invocation::new(
            "ghp_abcdefghijklmnopqrstuvwxyz0123456789 x",
            "/s/a".into(),
            "/p".into(),
        );
        let r = render(&skill, &inv);
        let ctx = Context {
            cwd: "/p".into(),
            shell: crate::exec::Shell::Bash,
            timeout_secs: 120,
            auto_mode: false,
            platform: "linux",
            permission_sources: vec![],
            source_sha256: sha256(skill.source.as_bytes()),
        };
        let info = SkillInfo {
            name: "a".into(),
            description: "d".into(),
            path: "a/SKILL.md".into(),
            source: "project".into(),
        };
        let t = Trace::new(
            "skillsdbg test",
            info,
            &inv.args,
            "s",
            false,
            r,
            vec![],
            ctx,
        );
        let (v, n) = t.redacted();
        assert!(n > 0);
        let text = v["output"]["text"].as_str().unwrap();
        assert_eq!(text, "Key: [redacted] then x\n");
        assert_eq!(v["output"]["chars"], text.chars().count());
        assert!(v["replacements"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.get("output_range").is_none()));
        assert!(!v.to_string().contains("ghp_abc"));
    }

    #[test]
    fn redacts_tokens_stuck_to_punctuation() {
        let (r, n) = redact(
            "issue #ghp_abcdefghijklmnopqrstuvwxyz0123456789 and (sk-ant-api03-abcdefghijklmnop)",
        );
        assert_eq!(n, 2, "{r}");
        assert_eq!(r, "issue #[redacted] and ([redacted])");
    }

    /// The checked-in schema must match the types. After a deliberate
    /// format change: `UPDATE_SCHEMA=1 cargo test -p skillsdbg-core schema`.
    #[test]
    fn schema_is_up_to_date() {
        let schema = schemars::schema_for!(Trace);
        let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/skillsdbg.trace.v1.schema.json");
        if std::env::var_os("UPDATE_SCHEMA").is_some() {
            std::fs::write(&path, &text).unwrap();
        }
        let saved = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(saved == text, "docs/skillsdbg.trace.v1.schema.json is stale: run UPDATE_SCHEMA=1 cargo test -p skillsdbg-core schema");
    }

    #[test]
    fn leaves_ordinary_text_alone() {
        let text = "skills are great: sk-short and task-123 and the token count is 40";
        assert_eq!(redact(text), (text.to_string(), 0));
    }
}
