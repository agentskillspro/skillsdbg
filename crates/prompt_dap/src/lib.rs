//! Debug Adapter Protocol implementation for PromptDbg.
//!
//! Provides:
//! - Launch/attach
//! - Breakpoints
//! - Step/continue
//! - Variable inspection

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};

use prompt_ir::{PromptIR, TraceStep};
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod protocol;
mod server;

pub use protocol::*;
pub use server::DebugServer;

/// Sequence number generator for DAP messages.
static SEQ: AtomicI64 = AtomicI64::new(1);

fn next_seq() -> i64 {
    SEQ.fetch_add(1, Ordering::SeqCst)
}

/// Debug session state.
#[derive(Debug)]
pub struct DebugSession {
    /// Source file being debugged
    pub source_path: Option<PathBuf>,
    /// Source content
    pub source_content: Option<String>,
    /// Generated IR
    pub ir: Option<PromptIR>,
    /// Template context (variables)
    pub context: Value,
    /// Set breakpoints (line numbers)
    pub breakpoints: Vec<u32>,
    /// Current execution state
    pub state: ExecutionState,
    /// Execution trace
    pub trace: Vec<TraceStep>,
    /// Current step index
    pub current_step: usize,
    /// Variables at current step
    pub variables: HashMap<String, Value>,
    /// Template-only mode
    pub template_only: bool,
    /// Source lines for mapping
    pub source_lines: Vec<String>,
}

/// Execution state of the debug session.
#[derive(Debug, Clone, PartialEq)]
pub enum ExecutionState {
    /// Not started
    NotStarted,
    /// Running
    Running,
    /// Paused at breakpoint
    Paused { line: u32, reason: String },
    /// Stopped (completed or error)
    Stopped { reason: String },
}

impl Default for DebugSession {
    fn default() -> Self {
        Self {
            source_path: None,
            source_content: None,
            ir: None,
            context: Value::Object(Default::default()),
            breakpoints: Vec::new(),
            state: ExecutionState::NotStarted,
            trace: Vec::new(),
            current_step: 0,
            variables: HashMap::new(),
            template_only: false,
            source_lines: Vec::new(),
        }
    }
}

impl DebugSession {
    /// Check if a line has a breakpoint.
    pub fn has_breakpoint(&self, line: u32) -> bool {
        self.breakpoints.contains(&line)
    }

    /// Get the current line number based on step index.
    pub fn current_line(&self) -> u32 {
        // Map step index to line number (1-based)
        // In a real implementation, this would use IR node ranges
        (self.current_step as u32).saturating_add(1).min(self.source_lines.len() as u32)
    }

    /// Get variables for the current scope.
    pub fn get_variables(&self) -> Vec<Variable> {
        let mut vars = Vec::new();

        // Add context variables
        if let Value::Object(map) = &self.context {
            for (key, value) in map {
                vars.push(Variable {
                    name: key.clone(),
                    value: format_value(value),
                    type_name: Some(value_type(value)),
                    variables_reference: 0,
                });
            }
        }

        // Add trace step info if available
        if let Some(step) = self.trace.get(self.current_step) {
            vars.push(Variable {
                name: "_step_kind".to_string(),
                value: format!("{}", step.kind),
                type_name: Some("string".to_string()),
                variables_reference: 0,
            });

            if let Some(explanation) = &step.explanation {
                vars.push(Variable {
                    name: "_explanation".to_string(),
                    value: format!("\"{}\"", explanation),
                    type_name: Some("string".to_string()),
                    variables_reference: 0,
                });
            }

            if let Some(answer) = &step.partial_answer {
                vars.push(Variable {
                    name: "_partial_answer".to_string(),
                    value: format!("\"{}\"", answer),
                    type_name: Some("string".to_string()),
                    variables_reference: 0,
                });
            }

            if !step.rules_used.is_empty() {
                vars.push(Variable {
                    name: "_rules_used".to_string(),
                    value: format!("{:?}", step.rules_used),
                    type_name: Some("array".to_string()),
                    variables_reference: 0,
                });
            }
        }

        vars
    }
}

/// A variable in the debug view.
#[derive(Debug, Clone, Serialize)]
pub struct Variable {
    pub name: String,
    pub value: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub type_name: Option<String>,
    #[serde(rename = "variablesReference")]
    pub variables_reference: i64,
}

/// A breakpoint.
#[derive(Debug, Clone, Serialize)]
pub struct Breakpoint {
    pub id: Option<i64>,
    pub verified: bool,
    pub line: Option<u32>,
    pub message: Option<String>,
}

/// A stack frame.
#[derive(Debug, Clone, Serialize)]
pub struct StackFrame {
    pub id: i64,
    pub name: String,
    pub source: Option<Source>,
    pub line: u32,
    pub column: u32,
}

/// A source file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub name: Option<String>,
    pub path: Option<String>,
}

/// A thread.
#[derive(Debug, Clone, Serialize)]
pub struct Thread {
    pub id: i64,
    pub name: String,
}

/// A scope.
#[derive(Debug, Clone, Serialize)]
pub struct Scope {
    pub name: String,
    pub variables_reference: i64,
    pub expensive: bool,
}

/// Format a JSON value for display.
fn format_value(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => format!("\"{}\"", s),
        Value::Array(arr) => format!("[{} items]", arr.len()),
        Value::Object(obj) => format!("{{{} properties}}", obj.len()),
    }
}

/// Get the type name of a JSON value.
fn value_type(value: &Value) -> String {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
    .to_string()
}

/// Run the DAP server on stdin/stdout.
pub async fn run_server() {
    let server = DebugServer::new();
    server.run().await;
}
