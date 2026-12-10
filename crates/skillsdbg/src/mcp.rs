//! `skillsdbg mcp`: the same checks, previews and fixes as tools an agent
//! can call (Model Context Protocol over stdio, one JSON-RPC message per
//! line).
//!
//!   claude mcp add skillsdbg -- skillsdbg mcp
//!   codex mcp add skillsdbg -- skillsdbg mcp
//!
//! Every tool returns JSON (the same documents the CLI prints with
//! `--json`), so agents never parse terminal output. Paths are relative to
//! the directory the server was started in.

use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::time::Duration;

use crate::commands::check::{self, FixMode};
use crate::commands::doctor;
use crate::skills::{self, RunOptions};

const PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "skillsdbg renders Agent Skills (SKILL.md) the way Claude Code does and finds what breaks them at runtime. \
Start with skillsdbg_overview to list the skills and their problems, use skillsdbg_check for every finding with its line and fix, \
skillsdbg_fix to apply the safe repairs (all=true also applies fixes that change behaviour or permissions; ask the user first), \
and skillsdbg_render to see the exact text the model reads for some arguments. skillsdbg_exec also runs the skill's shell \
commands on this machine: ask the user before using it. Finding codes are explained by skillsdbg_explain.";

/// Tool definitions, as `tools/list` returns them.
fn tools() -> Value {
    let skill_target = json!({
        "type": "string",
        "description": "A skill name (as typed after /), a skill folder, a SKILL.md path, or a directory of skills. Omit for every skill in this project."
    });
    let skill_name =
        json!({"type": "string", "description": "Skill name, folder or SKILL.md path."});
    let args_schema =
        json!({"type": "string", "description": "The arguments exactly as typed after /name."});
    let auto_mode = json!({"type": "boolean", "description": "Simulate auto mode: commands no rule allows don't abort."});
    json!([
        {
            "name": "skillsdbg_overview",
            "title": "List skills and their problems",
            "description": "Every skill the agent would load from this project and ~/.claude/skills, plus other SKILL.md files in the project: where it loads from, tokens in context at startup and when it runs, error and warning counts, and the top problem. Start here.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "Look only under this directory."}
            }},
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "skillsdbg_check",
            "title": "Check skills",
            "description": "Every finding for the given skills: code, severity (error, warning, info), message, 0-based line/column span, a help line, and a machine-applicable fix (edits) when one exists. Errors mean the skill won't work as written.",
            "inputSchema": {"type": "object", "properties": {
                "target": skill_target,
                "include_info": {"type": "boolean", "description": "Include info-level notes (default false)."}
            }},
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "skillsdbg_fix",
            "title": "Apply fixes",
            "description": "Apply fixes to the skill files and return what changed and what's left. By default only safe repairs (mistyped paths, YAML quoting and types, tool-name typos, relative script paths). With all=true, also fixes that change behaviour or permissions (pre-approving commands in allowed-tools, escaping $5, renaming): confirm with the user before using all=true.",
            "inputSchema": {"type": "object", "properties": {
                "target": skill_target,
                "all": {"type": "boolean", "description": "Also apply fixes that change behaviour or permissions."}
            }},
            "annotations": {"destructiveHint": false, "idempotentHint": true}
        },
        {
            "name": "skillsdbg_render",
            "title": "Show what the model reads",
            "description": "Render a skill for some arguments the way Claude Code does, without running anything: placeholders filled, each !`command` shown with its permission verdict, and whether the agent would abort. Returns a skillsdbg.trace/v1 document; output.text is what the model reads, aborted says why it wouldn't get it.",
            "inputSchema": {"type": "object", "required": ["skill"], "properties": {
                "skill": skill_name.clone(),
                "args": args_schema.clone(),
                "auto_mode": auto_mode.clone()
            }},
            "annotations": {"readOnlyHint": true}
        },
        {
            "name": "skillsdbg_exec",
            "title": "Run a skill's commands",
            "description": "Like skillsdbg_render, but runs the skill's !`commands` for real in this directory, as the agent would, so output.text has their real output and a failing command shows up as the abort. These are shell commands from the skill: ask the user first.",
            "inputSchema": {"type": "object", "required": ["skill"], "properties": {
                "skill": skill_name,
                "args": args_schema,
                "auto_mode": auto_mode,
                "timeout_secs": {"type": "integer", "description": "Seconds per command (default 120)."}
            }},
            "annotations": {"readOnlyHint": false, "destructiveHint": true, "openWorldHint": true}
        },
        {
            "name": "skillsdbg_explain",
            "title": "Explain finding codes",
            "description": "What a finding code means and its severity; without a code, every check.",
            "inputSchema": {"type": "object", "properties": {
                "code": {"type": "string", "description": "e.g. broken-link"}
            }},
            "annotations": {"readOnlyHint": true}
        }
    ])
}

fn call(name: &str, args: &Value) -> Result<Value> {
    let str_arg = |k: &str| {
        args.get(k)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
    };
    let bool_arg = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    match name {
        "skillsdbg_overview" => {
            let (rows, unreadable) = doctor::rows(str_arg("path").map(std::path::Path::new))?;
            Ok(json!({ "skills": rows, "unreadable": unreadable }))
        }
        "skillsdbg_check" | "skillsdbg_fix" => {
            let mode = match (name, bool_arg("all")) {
                ("skillsdbg_fix", true) => FixMode::All,
                ("skillsdbg_fix", false) => FixMode::Safe,
                _ => FixMode::None,
            };
            let (loaded, unreadable) = check::collect(str_arg("target"))?;
            let (loaded, fixed) = check::fix_all(loaded, mode)?;
            let include_info = bool_arg("include_info");
            let skills: Vec<Value> = loaded
                .iter()
                .map(|l| {
                    let mut d = l.diagnostics();
                    if !include_info {
                        d.retain(|d| d.severity != skillsdbg_core::Severity::Info);
                    }
                    json!({
                        "name": l.name,
                        "path": l.display,
                        "diagnostics": d,
                        "fixed": fixed.iter().find(|(p, _)| *p == l.display).map(|(_, a)| a.clone()).unwrap_or_default(),
                    })
                })
                .collect();
            let errors: usize = skills
                .iter()
                .flat_map(|s| s["diagnostics"].as_array().cloned().unwrap_or_default())
                .filter(|d| d["severity"] == "error")
                .count();
            Ok(json!({ "skills": skills, "errors": errors, "unreadable": unreadable }))
        }
        "skillsdbg_render" | "skillsdbg_exec" => {
            let skill = str_arg("skill").ok_or_else(|| anyhow!("`skill` is required"))?;
            let l = skills::resolve(Some(skill))?;
            let opts = RunOptions {
                exec: name == "skillsdbg_exec",
                timeout: Duration::from_secs(
                    args.get("timeout_secs")
                        .and_then(Value::as_u64)
                        .unwrap_or(120),
                ),
                auto_mode: bool_arg("auto_mode"),
            };
            let trace = l.trace(
                args.get("args").and_then(Value::as_str).unwrap_or(""),
                opts,
                &mut |_: &str| true,
            );
            Ok(serde_json::to_value(trace)?)
        }
        "skillsdbg_explain" => match str_arg("code") {
            Some(code) => skillsdbg_core::check::CHECKS
                .iter()
                .find(|c| c.0 == code)
                .map(|(c, s, m)| json!({ "code": c, "severity": s, "meaning": m }))
                .ok_or_else(|| anyhow!("unknown code `{code}`")),
            None => Ok(json!(skillsdbg_core::check::CHECKS
                .iter()
                .map(|(c, s, m)| json!({ "code": c, "severity": s, "meaning": m }))
                .collect::<Vec<_>>())),
        },
        other => Err(anyhow!("unknown tool `{other}`")),
    }
}

/// Handle one JSON-RPC message; `None` for notifications.
fn handle(msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or(PROTOCOLS[0]);
            let version = if PROTOCOLS.contains(&asked) {
                asked
            } else {
                PROTOCOLS[0]
            };
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "skillsdbg", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        // Nothing to offer, but clients ask.
        "resources/list" => Ok(json!({ "resources": [] })),
        "resources/templates/list" => Ok(json!({ "resourceTemplates": [] })),
        "prompts/list" => Ok(json!({ "prompts": [] })),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            // A tool that fails is a result the model can read, not a protocol error.
            Ok(match call(name, &args) {
                Ok(value) => json!({
                    "content": [{ "type": "text", "text": serde_json::to_string_pretty(&value).unwrap_or_default() }],
                    "structuredContent": if value.is_object() { value.clone() } else { json!({ "result": value }) },
                }),
                Err(e) => {
                    json!({ "content": [{ "type": "text", "text": format!("{e:#}") }], "isError": true })
                }
            })
        }
        _ => Err(json!({ "code": -32601, "message": format!("method not found: {method}") })),
    };
    Some(match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
    })
}

/// Serve MCP on stdin/stdout until stdin closes.
pub fn serve() -> Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Array(batch)) => {
                let replies: Vec<Value> = batch.iter().filter_map(handle).collect();
                (!replies.is_empty()).then_some(Value::Array(replies))
            }
            Ok(msg) => handle(&msg),
            Err(e) => Some(
                json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("parse error: {e}") } }),
            ),
        };
        if let Some(reply) = reply {
            writeln!(stdout, "{reply}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_tools_with_valid_names() {
        let tools = tools();
        for t in tools.as_array().unwrap() {
            let name = t["name"].as_str().unwrap();
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
                "{name}"
            );
            assert_eq!(t["inputSchema"]["type"], "object");
        }
    }

    #[test]
    fn handshake_and_errors() {
        let init = handle(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}})).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert!(handle(&json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none());
        let missing = handle(&json!({"jsonrpc":"2.0","id":2,"method":"nope"})).unwrap();
        assert_eq!(missing["error"]["code"], -32601);
        let bad = handle(&json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"skillsdbg_render","arguments":{}}})).unwrap();
        assert_eq!(bad["result"]["isError"], true);
        let resources = handle(&json!({"jsonrpc":"2.0","id":5,"method":"resources/list"})).unwrap();
        assert_eq!(resources["result"]["resources"], json!([]));
        let read_only: Vec<_> = tools()
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["annotations"]["readOnlyHint"] == true)
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        assert!(
            read_only.contains(&"skillsdbg_render".to_string()),
            "a preview runs nothing"
        );
        assert!(!read_only.contains(&"skillsdbg_exec".to_string()));
        let explain = handle(&json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"skillsdbg_explain","arguments":{"code":"broken-link"}}})).unwrap();
        assert_eq!(explain["result"]["structuredContent"]["severity"], "error");
    }
}
