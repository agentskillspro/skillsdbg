//! DAP server implementation.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::sync::Arc;

use prompt_ir::{TraceStep, TraceStepKind};
use serde_json::{json, Value};
use tokio::sync::RwLock;
use tracing::{debug, error};

use crate::protocol::*;
use crate::{Breakpoint, DebugSession, ExecutionState, Scope, Source, StackFrame, Thread};

/// The PromptDbg debug adapter server.
pub struct DebugServer {
    session: Arc<RwLock<DebugSession>>,
}

impl DebugServer {
    pub fn new() -> Self {
        Self {
            session: Arc::new(RwLock::new(DebugSession::default())),
        }
    }

    /// Run the server on stdin/stdout.
    pub async fn run(&self) {
        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout();
        let reader = BufReader::new(stdin.lock());
        let mut lines = reader.lines();

        loop {
            // Read Content-Length header
            let header = match lines.next() {
                Some(Ok(line)) => line,
                _ => break,
            };

            if !header.starts_with("Content-Length:") {
                continue;
            }

            let content_length: usize = header
                .trim_start_matches("Content-Length:")
                .trim()
                .parse()
                .unwrap_or(0);

            // Skip empty line
            let _ = lines.next();

            // Read content
            let mut content = vec![0u8; content_length];
            if std::io::stdin().read_exact(&mut content).is_err() {
                break;
            }

            let content_str = String::from_utf8_lossy(&content);
            debug!("Received: {}", content_str);

            // Parse request
            let request: Request = match serde_json::from_str(&content_str) {
                Ok(req) => req,
                Err(e) => {
                    error!("Failed to parse request: {}", e);
                    continue;
                }
            };

            // Handle request
            let responses = self.handle_request(&request).await;

            // Send responses
            for response in responses {
                let response_str = serde_json::to_string(&response).unwrap();
                let output = format!(
                    "Content-Length: {}\r\n\r\n{}",
                    response_str.len(),
                    response_str
                );
                debug!("Sending: {}", response_str);
                let _ = stdout.write_all(output.as_bytes());
                let _ = stdout.flush();
            }
        }
    }

    /// Handle a DAP request.
    async fn handle_request(&self, request: &Request) -> Vec<Value> {
        let mut responses = Vec::new();

        match request.command.as_str() {
            "initialize" => {
                let caps = Capabilities::promptdbg();
                responses.push(serde_json::to_value(Response::success(
                    request,
                    Some(serde_json::to_value(caps).unwrap()),
                )).unwrap());

                // Send initialized event
                responses.push(serde_json::to_value(Event::initialized()).unwrap());
            }

            "launch" => {
                if let Some(args) = &request.arguments {
                    match serde_json::from_value::<LaunchArguments>(args.clone()) {
                        Ok(launch_args) => {
                            let result = self.handle_launch(launch_args).await;
                            match result {
                                Ok(_) => {
                                    responses.push(
                                        serde_json::to_value(Response::success(request, None))
                                            .unwrap(),
                                    );
                                }
                                Err(e) => {
                                    responses.push(
                                        serde_json::to_value(Response::error(request, &e))
                                            .unwrap(),
                                    );
                                }
                            }
                        }
                        Err(e) => {
                            responses.push(
                                serde_json::to_value(Response::error(
                                    request,
                                    &format!("Invalid launch arguments: {}", e),
                                ))
                                .unwrap(),
                            );
                        }
                    }
                }
            }

            "setBreakpoints" => {
                if let Some(args) = &request.arguments {
                    match serde_json::from_value::<SetBreakpointsArguments>(args.clone()) {
                        Ok(bp_args) => {
                            let breakpoints = self.handle_set_breakpoints(bp_args).await;
                            responses.push(
                                serde_json::to_value(Response::success(
                                    request,
                                    Some(json!({ "breakpoints": breakpoints })),
                                ))
                                .unwrap(),
                            );
                        }
                        Err(e) => {
                            responses.push(
                                serde_json::to_value(Response::error(
                                    request,
                                    &format!("Invalid breakpoints: {}", e),
                                ))
                                .unwrap(),
                            );
                        }
                    }
                }
            }

            "configurationDone" => {
                responses
                    .push(serde_json::to_value(Response::success(request, None)).unwrap());

                // Start execution
                let session = self.session.read().await;
                if session.source_content.is_some() {
                    drop(session);

                    // Send stopped event if has breakpoint at line 1
                    let session = self.session.read().await;
                    if session.has_breakpoint(1) {
                        responses.push(
                            serde_json::to_value(Event::stopped("entry", 1, Some("Stopped on entry")))
                                .unwrap(),
                        );
                    }
                }
            }

            "threads" => {
                let threads = vec![Thread {
                    id: 1,
                    name: "Prompt Execution".to_string(),
                }];
                responses.push(
                    serde_json::to_value(Response::success(
                        request,
                        Some(json!({ "threads": threads })),
                    ))
                    .unwrap(),
                );
            }

            "stackTrace" => {
                let session = self.session.read().await;
                let frames = self.get_stack_frames(&session);
                responses.push(
                    serde_json::to_value(Response::success(
                        request,
                        Some(json!({
                            "stackFrames": frames,
                            "totalFrames": frames.len(),
                        })),
                    ))
                    .unwrap(),
                );
            }

            "scopes" => {
                let scopes = vec![
                    Scope {
                        name: "Context".to_string(),
                        variables_reference: 1,
                        expensive: false,
                    },
                    Scope {
                        name: "Trace".to_string(),
                        variables_reference: 2,
                        expensive: false,
                    },
                ];
                responses.push(
                    serde_json::to_value(Response::success(
                        request,
                        Some(json!({ "scopes": scopes })),
                    ))
                    .unwrap(),
                );
            }

            "variables" => {
                let session = self.session.read().await;
                let variables = session.get_variables();
                responses.push(
                    serde_json::to_value(Response::success(
                        request,
                        Some(json!({ "variables": variables })),
                    ))
                    .unwrap(),
                );
            }

            "continue" => {
                responses
                    .push(serde_json::to_value(Response::success(request, None)).unwrap());

                // Resume execution
                {
                    let mut session = self.session.write().await;
                    session.state = ExecutionState::Running;
                }

                // Simulate running to next breakpoint or end
                let stopped = self.run_to_breakpoint_or_end().await;
                if let Some(event) = stopped {
                    responses.push(serde_json::to_value(event).unwrap());
                }
            }

            "next" | "stepIn" | "stepOut" => {
                responses
                    .push(serde_json::to_value(Response::success(request, None)).unwrap());

                // Step to next line
                {
                    let mut session = self.session.write().await;
                    if session.current_step < session.trace.len().saturating_sub(1) {
                        session.current_step += 1;
                        let line = session.current_line();
                        session.state = ExecutionState::Paused {
                            line,
                            reason: "step".to_string(),
                        };
                    } else {
                        session.state = ExecutionState::Stopped {
                            reason: "completed".to_string(),
                        };
                    }
                }

                let session = self.session.read().await;
                match &session.state {
                    ExecutionState::Paused { .. } => {
                        responses.push(
                            serde_json::to_value(Event::stopped("step", 1, None)).unwrap(),
                        );
                    }
                    ExecutionState::Stopped { .. } => {
                        responses.push(serde_json::to_value(Event::terminated()).unwrap());
                    }
                    _ => {}
                }
            }

            "evaluate" => {
                if let Some(args) = &request.arguments {
                    match serde_json::from_value::<EvaluateArguments>(args.clone()) {
                        Ok(eval_args) => {
                            let result = self.handle_evaluate(eval_args).await;
                            responses.push(
                                serde_json::to_value(Response::success(
                                    request,
                                    Some(json!({
                                        "result": result,
                                        "variablesReference": 0,
                                    })),
                                ))
                                .unwrap(),
                            );
                        }
                        Err(_) => {
                            responses.push(
                                serde_json::to_value(Response::success(
                                    request,
                                    Some(json!({
                                        "result": "",
                                        "variablesReference": 0,
                                    })),
                                ))
                                .unwrap(),
                            );
                        }
                    }
                }
            }

            "disconnect" | "terminate" => {
                responses
                    .push(serde_json::to_value(Response::success(request, None)).unwrap());
                responses.push(serde_json::to_value(Event::terminated()).unwrap());
            }

            _ => {
                responses.push(
                    serde_json::to_value(Response::error(
                        request,
                        &format!("Unknown command: {}", request.command),
                    ))
                    .unwrap(),
                );
            }
        }

        responses
    }

    /// Handle launch request.
    async fn handle_launch(&self, args: LaunchArguments) -> Result<(), String> {
        let path = PathBuf::from(&args.program);

        // Read source file
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Load context
        let context = if let Some(ctx) = args.context {
            ctx
        } else if let Some(ctx_file) = args.context_file {
            let ctx_content = std::fs::read_to_string(&ctx_file)
                .map_err(|e| format!("Failed to read context file: {}", e))?;
            serde_json::from_str(&ctx_content)
                .map_err(|e| format!("Failed to parse context: {}", e))?
        } else {
            Value::Object(Default::default())
        };

        // Parse source lines
        let source_lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();

        // Update session
        let mut session = self.session.write().await;
        session.source_path = Some(path);
        session.source_content = Some(content.clone());
        session.source_lines = source_lines;
        session.context = context;
        session.template_only = args.template_only;
        session.state = ExecutionState::NotStarted;

        // Generate initial trace steps based on source lines
        let trace_steps: Vec<TraceStep> = session.source_lines.iter().enumerate()
            .filter_map(|(i, line)| {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    Some(TraceStep::new(i as u32, TraceStepKind::Execution)
                        .with_explanation(format!("Line {}: {}", i + 1, trimmed)))
                } else {
                    None
                }
            })
            .collect();
        session.trace = trace_steps;

        Ok(())
    }

    /// Handle set breakpoints request.
    async fn handle_set_breakpoints(&self, args: SetBreakpointsArguments) -> Vec<Breakpoint> {
        let mut session = self.session.write().await;
        session.breakpoints.clear();

        let mut result = Vec::new();
        for (i, bp) in args.breakpoints.iter().enumerate() {
            session.breakpoints.push(bp.line);
            result.push(Breakpoint {
                id: Some(i as i64 + 1),
                verified: true,
                line: Some(bp.line),
                message: None,
            });
        }

        result
    }

    /// Get stack frames for current state.
    fn get_stack_frames(&self, session: &DebugSession) -> Vec<StackFrame> {
        let mut frames = Vec::new();

        let (line, name) = match &session.state {
            ExecutionState::Paused { line, reason } => (*line, reason.clone()),
            ExecutionState::Running => {
                let current_line = session.current_line();
                (current_line, format!("Step {}", session.current_step))
            }
            _ => (1, "Prompt".to_string()),
        };

        frames.push(StackFrame {
            id: 1,
            name,
            source: session.source_path.as_ref().map(|p| Source {
                name: p.file_name().map(|n| n.to_string_lossy().to_string()),
                path: Some(p.display().to_string()),
            }),
            line,
            column: 1,
        });

        frames
    }

    /// Handle evaluate request.
    async fn handle_evaluate(&self, args: EvaluateArguments) -> String {
        let session = self.session.read().await;

        // Look up variable in context
        if let Value::Object(map) = &session.context {
            if let Some(value) = map.get(&args.expression) {
                return crate::format_value(value);
            }
        }

        // Check if it's a path expression like "context.name"
        if args.expression.starts_with("context.") {
            let path = args.expression.strip_prefix("context.").unwrap();
            if let Value::Object(map) = &session.context {
                if let Some(value) = map.get(path) {
                    return crate::format_value(value);
                }
            }
        }

        format!("Unknown: {}", args.expression)
    }

    /// Run until breakpoint or end.
    async fn run_to_breakpoint_or_end(&self) -> Option<Event> {
        let mut session = self.session.write().await;

        while session.current_step < session.trace.len() {
            let line = session.current_line();

            if session.has_breakpoint(line) {
                session.state = ExecutionState::Paused {
                    line,
                    reason: "breakpoint".to_string(),
                };
                return Some(Event::stopped("breakpoint", 1, Some("Hit breakpoint")));
            }

            session.current_step += 1;
        }

        // Execution completed
        session.state = ExecutionState::Stopped {
            reason: "completed".to_string(),
        };
        Some(Event::terminated())
    }
}

impl Default for DebugServer {
    fn default() -> Self {
        Self::new()
    }
}
