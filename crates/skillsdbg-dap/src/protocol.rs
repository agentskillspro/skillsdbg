//! DAP protocol types.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Base protocol message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolMessage {
    pub seq: i64,
    #[serde(rename = "type")]
    pub msg_type: String,
}

/// A request message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Request {
    pub seq: i64,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub command: String,
    #[serde(default)]
    pub arguments: Option<Value>,
}

/// A response message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub seq: i64,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub request_seq: i64,
    pub success: bool,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

impl Response {
    pub fn success(request: &Request, body: Option<Value>) -> Self {
        Self {
            seq: super::next_seq(),
            msg_type: "response".to_string(),
            request_seq: request.seq,
            success: true,
            command: request.command.clone(),
            message: None,
            body,
        }
    }

    pub fn error(request: &Request, message: &str) -> Self {
        Self {
            seq: super::next_seq(),
            msg_type: "response".to_string(),
            request_seq: request.seq,
            success: false,
            command: request.command.clone(),
            message: Some(message.to_string()),
            body: None,
        }
    }
}

/// An event message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub seq: i64,
    #[serde(rename = "type")]
    pub msg_type: String,
    pub event: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

impl Event {
    pub fn new(event: &str, body: Option<Value>) -> Self {
        Self {
            seq: super::next_seq(),
            msg_type: "event".to_string(),
            event: event.to_string(),
            body,
        }
    }

    pub fn initialized() -> Self {
        Self::new("initialized", None)
    }

    pub fn stopped(reason: &str, thread_id: i64, description: Option<&str>) -> Self {
        let mut body = serde_json::json!({
            "reason": reason,
            "threadId": thread_id,
        });

        if let Some(desc) = description {
            body["description"] = serde_json::json!(desc);
        }

        Self::new("stopped", Some(body))
    }

    pub fn terminated() -> Self {
        Self::new("terminated", None)
    }

    pub fn exited(exit_code: i32) -> Self {
        Self::new("exited", Some(serde_json::json!({ "exitCode": exit_code })))
    }

    /// A stop on the one thread, with the breakpoints that caused it.
    pub fn stopped_at(reason: &str, description: &str, hit: &[i64]) -> Self {
        let mut body = serde_json::json!({
            "reason": reason,
            "threadId": 1,
            "description": description,
            "allThreadsStopped": true,
        });
        if !hit.is_empty() {
            body["hitBreakpointIds"] = serde_json::json!(hit);
        }
        Self::new("stopped", Some(body))
    }

    pub fn output(category: &str, output: &str) -> Self {
        Self::new(
            "output",
            Some(serde_json::json!({
                "category": category,
                "output": output,
            })),
        )
    }

    pub fn breakpoint(reason: &str, breakpoint: &super::Breakpoint) -> Self {
        Self::new(
            "breakpoint",
            Some(serde_json::json!({
                "reason": reason,
                "breakpoint": breakpoint,
            })),
        )
    }
}

/// `launch` (and `attach`) request arguments.
///
/// Unknown fields are ignored: VS Code adds its own (`__sessionId`, `type`,
/// `name`, ...).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LaunchArguments {
    // Skills.
    /// A SKILL.md, or the skill's folder.
    pub skill: Option<String>,
    /// The argument string as typed after `/name` (an array of words is
    /// also accepted and joined).
    pub args: Option<Value>,
    /// Run the skill's !`commands` for real (default: false, a dry run).
    pub exec: Option<bool>,
    /// Seconds each command may run (default 120, like Claude Code). A
    /// running command can't be stopped early: Stop waits for it (or for
    /// its timeout).
    pub timeout: Option<f64>,
    /// Simulate auto mode: a command the permission check doesn't allow
    /// still runs (deny and ask rules still abort). Default false.
    pub auto_mode: Option<bool>,
    /// `${CLAUDE_SESSION_ID}` (default: a fresh id).
    pub session_id: Option<String>,

    // Shared.
    /// The project directory: where commands run, and
    /// `${CLAUDE_PROJECT_DIR}` (default: the adapter's working directory).
    pub cwd: Option<String>,
    /// Stop before the first step.
    pub stop_on_entry: bool,

    // Templates, and the legacy skill fields.
    /// A `.prompt.rtpl` template, or (legacy) a SKILL.md.
    pub program: Option<String>,
    /// Template context (JSON).
    pub context: Option<Value>,
    /// Template context file path.
    pub context_file: Option<String>,
    /// Template-only mode (no LLM call).
    pub template_only: bool,
    /// Legacy name for `args`.
    pub skill_args: Option<String>,
    /// Legacy inverse of `exec`.
    pub no_commands: Option<bool>,
}

impl LaunchArguments {
    /// The SKILL.md to debug, if this launch is for a skill: `skill`, or a
    /// `program` that is a SKILL.md or a folder holding one.
    pub fn skill_path(&self) -> Option<String> {
        if let Some(s) = self.skill.as_ref().filter(|s| !s.trim().is_empty()) {
            return Some(s.clone());
        }
        let program = self.program.as_ref()?;
        let path = std::path::Path::new(program);
        let named_skill = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("SKILL.md"));
        (named_skill || path.join("SKILL.md").is_file()).then(|| program.clone())
    }

    /// The raw argument string.
    pub fn skill_arguments(&self) -> String {
        match &self.args {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| {
                    let s = v
                        .as_str()
                        .map(String::from)
                        .unwrap_or_else(|| v.to_string());
                    if s.is_empty() || s.contains(char::is_whitespace) {
                        format!("\"{s}\"")
                    } else {
                        s
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
            Some(Value::Number(n)) => n.to_string(),
            _ => self.skill_args.clone().unwrap_or_default(),
        }
    }

    /// Whether to run the skill's commands: `exec`, else `!noCommands`,
    /// else no.
    pub fn exec_commands(&self) -> bool {
        self.exec.or(self.no_commands.map(|n| !n)).unwrap_or(false)
    }
}

/// Set breakpoints request arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetBreakpointsArguments {
    pub source: super::Source,
    #[serde(default)]
    pub breakpoints: Vec<SourceBreakpoint>,
}

/// A source breakpoint.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceBreakpoint {
    pub line: u32,
    pub condition: Option<String>,
}

/// Stack trace request arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StackTraceArguments {
    pub thread_id: i64,
    pub start_frame: Option<i64>,
    pub levels: Option<i64>,
}

/// Scopes request arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopesArguments {
    pub frame_id: i64,
}

/// Variables request arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VariablesArguments {
    pub variables_reference: i64,
}

/// Evaluate request arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvaluateArguments {
    pub expression: String,
    pub frame_id: Option<i64>,
    pub context: Option<String>,
}

/// Initialize request arguments.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeArguments {
    pub client_id: Option<String>,
    pub client_name: Option<String>,
    pub adapter_id: String,
    #[serde(default)]
    pub lines_start_at1: bool,
    #[serde(default)]
    pub columns_start_at1: bool,
    pub path_format: Option<String>,
    #[serde(default)]
    pub supports_variable_type: bool,
    #[serde(default)]
    pub supports_variable_paging: bool,
    #[serde(default)]
    pub supports_run_in_terminal_request: bool,
}

/// Capabilities sent in initialize response.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub supports_configuration_done_request: bool,
    pub supports_function_breakpoints: bool,
    pub supports_conditional_breakpoints: bool,
    pub supports_evaluate_for_hovers: bool,
    pub supports_step_back: bool,
    pub supports_set_variable: bool,
    pub supports_restart_frame: bool,
    pub supports_goto_targets_request: bool,
    pub supports_step_in_targets_request: bool,
    pub supports_completions_request: bool,
    pub supports_modules_request: bool,
    pub supports_restart_request: bool,
    pub supports_value_formatting_options: bool,
    pub supports_exception_info_request: bool,
    pub supports_terminate_request: bool,
    pub supports_delayed_stack_trace_loading: bool,
    pub supports_loaded_sources_request: bool,
    pub supports_log_points: bool,
    pub supports_terminate_threads_request: bool,
    pub supports_set_expression: bool,
    pub supports_terminate_debuggee: bool,
    pub supports_read_memory_request: bool,
    pub supports_disassemble_request: bool,
    pub supports_cancel_request: bool,
    pub supports_breakpoint_locations_request: bool,
    pub supports_clipboard_context: bool,
    pub supports_stepping_granularity: bool,
    pub supports_instruction_breakpoints: bool,
    pub supports_exception_filter_options: bool,
}

impl Capabilities {
    pub fn skillsdbg() -> Self {
        Self {
            supports_configuration_done_request: true,
            supports_evaluate_for_hovers: true,
            supports_terminate_request: true,
            ..Default::default()
        }
    }
}
