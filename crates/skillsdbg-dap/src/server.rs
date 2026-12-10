//! DAP server: the transport, request dispatch, and `.prompt.rtpl`
//! template debugging. Skills are debugged by [`crate::skill`].

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::{json, Value};
use skillsdbg_ir::{TraceStep, TraceStepKind};
use tracing::{debug, error, info};

use crate::protocol::*;
use crate::skill::{self, Resume, SkillConfig, SkillSession};
use crate::{
    Breakpoint, BreakpointLocation, DebugSession, ExecutionState, Scope, Source, StackFrame, Thread,
};

/// Where messages to the client go. Shared by the request loop and the
/// thread running a skill, one whole message at a time.
#[derive(Clone)]
pub struct Outbox(Arc<Mutex<Box<dyn Write + Send>>>);

impl Outbox {
    pub fn new(writer: Box<dyn Write + Send>) -> Self {
        Self(Arc::new(Mutex::new(writer)))
    }

    /// Send one message with its `Content-Length` header.
    pub fn send<T: Serialize>(&self, message: &T) {
        let Ok(body) = serde_json::to_string(message) else {
            return;
        };
        debug!("Sending: {body}");
        let mut w = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let _ = write!(w, "Content-Length: {}\r\n\r\n{body}", body.len());
        let _ = w.flush();
    }

    pub fn event(&self, event: Event) {
        self.send(&event);
    }

    /// Text in the Debug Console (`console`, `stdout` or `stderr`).
    pub fn console(&self, category: &str, text: &str) {
        self.event(Event::output(category, text));
    }
}

/// Read one `Content-Length`-framed message. `None` at end of input.
pub fn read_message(reader: &mut impl BufRead) -> std::io::Result<Option<String>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim();
        if line.is_empty() {
            if length.is_some() {
                break;
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("Content-Length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    let mut body = vec![0u8; length.unwrap_or(0)];
    reader.read_exact(&mut body)?;
    Ok(Some(String::from_utf8_lossy(&body).into_owned()))
}

/// The skill being debugged and the channel to its run.
struct SkillDebug {
    session: Arc<SkillSession>,
    resume: Option<Sender<Resume>>,
}

/// The skillsdbg debug adapter server.
pub struct DebugServer {
    out: Outbox,
    /// `.prompt.rtpl` debugging.
    session: DebugSession,
    skill: Option<SkillDebug>,
    /// Breakpoints set before `launch`, by file.
    pending: HashMap<PathBuf, Vec<u32>>,
}

impl DebugServer {
    /// A server that writes to stdout.
    pub fn new() -> Self {
        Self::with_writer(Box::new(std::io::stdout()))
    }

    /// A server that writes to `writer`; feed it requests with [`Self::serve`].
    pub fn with_writer(writer: Box<dyn Write + Send>) -> Self {
        Self {
            out: Outbox::new(writer),
            session: DebugSession::default(),
            skill: None,
            pending: HashMap::new(),
        }
    }

    /// Run the server on stdin/stdout.
    pub async fn run(self) {
        let task = tokio::task::spawn_blocking(move || {
            let mut server = self;
            let stdin = std::io::stdin();
            server.serve(stdin.lock());
        });
        if let Err(e) = task.await {
            error!("debug adapter stopped: {e}");
        }
    }

    /// Handle requests from `reader` until it ends or the client disconnects.
    pub fn serve(&mut self, mut reader: impl BufRead) {
        loop {
            let message = match read_message(&mut reader) {
                Ok(Some(m)) => m,
                Ok(None) => break,
                Err(e) => {
                    error!("Failed to read request: {e}");
                    break;
                }
            };
            debug!("Received: {message}");
            let request: Request = match serde_json::from_str(&message) {
                Ok(r) => r,
                Err(e) => {
                    error!("Failed to parse request: {e}");
                    continue;
                }
            };
            if request.msg_type != "request" {
                continue;
            }
            if !self.handle(&request) {
                break;
            }
        }
        // The client is gone: don't leave commands running for nobody.
        if let Some(s) = &self.skill {
            s.session.cancel(s.resume.as_ref());
        }
    }

    fn respond(&self, request: &Request, body: Option<Value>) {
        self.out.send(&Response::success(request, body));
    }

    fn fail(&self, request: &Request, message: &str) {
        self.out.send(&Response::error(request, message));
    }

    /// Handle one request. Returns false to stop serving.
    fn handle(&mut self, request: &Request) -> bool {
        let args = request.arguments.clone().unwrap_or(Value::Null);
        match request.command.as_str() {
            "initialize" => {
                self.respond(
                    request,
                    serde_json::to_value(Capabilities::skillsdbg()).ok(),
                );
                self.out.event(Event::initialized());
            }

            "launch" | "attach" => {
                let launch: LaunchArguments = if args.is_null() {
                    LaunchArguments::default()
                } else {
                    match serde_json::from_value(args) {
                        Ok(l) => l,
                        Err(e) => {
                            self.fail(request, &format!("Invalid launch arguments: {e}"));
                            return true;
                        }
                    }
                };
                let result = if launch.skill_path().is_some() {
                    self.launch_skill(&launch)
                } else if let Some(program) = launch.program.clone() {
                    self.launch_template(Path::new(&program), &launch)
                } else {
                    Err("launch needs `skill` (a SKILL.md or skill folder) or `program` (a .prompt.rtpl)".into())
                };
                match result {
                    Ok(()) => self.respond(request, None),
                    Err(e) => self.fail(request, &e),
                }
            }

            "setBreakpoints" => match serde_json::from_value::<SetBreakpointsArguments>(args) {
                Ok(bp) => {
                    let breakpoints = self.set_breakpoints(bp);
                    self.respond(request, Some(json!({ "breakpoints": breakpoints })));
                }
                Err(e) => self.fail(request, &format!("Invalid breakpoints: {e}")),
            },

            "setExceptionBreakpoints" | "setFunctionBreakpoints" => {
                self.respond(request, Some(json!({ "breakpoints": [] })));
            }

            "configurationDone" => {
                self.respond(request, None);
                if let Some(s) = &mut self.skill {
                    if s.resume.is_none() {
                        s.resume = Some(s.session.start(self.out.clone()));
                    }
                } else if self.session.source_content.is_some()
                    && (self.session.has_breakpoint(1) || self.session.stop_on_entry)
                {
                    self.session.state = ExecutionState::Paused {
                        line: 1,
                        reason: "entry".into(),
                    };
                    self.out
                        .event(Event::stopped("entry", 1, Some("Stopped on entry")));
                }
            }

            "threads" => {
                let name = if self.skill.is_some() {
                    "skill"
                } else {
                    "Prompt Execution"
                };
                let threads = vec![Thread {
                    id: 1,
                    name: name.into(),
                }];
                self.respond(request, Some(json!({ "threads": threads })));
            }

            "stackTrace" => {
                let frames = match &self.skill {
                    Some(s) => s.session.stack_frames(),
                    None => self.template_frames(),
                };
                self.respond(
                    request,
                    Some(json!({ "stackFrames": frames, "totalFrames": frames.len() })),
                );
            }

            "scopes" => {
                let scopes = match &self.skill {
                    Some(s) => s.session.scopes(),
                    None => vec![
                        Scope {
                            name: "Context".into(),
                            variables_reference: 1,
                            expensive: false,
                        },
                        Scope {
                            name: "Trace".into(),
                            variables_reference: 2,
                            expensive: false,
                        },
                    ],
                };
                self.respond(request, Some(json!({ "scopes": scopes })));
            }

            "variables" => {
                let reference = args
                    .get("variablesReference")
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let variables = match &self.skill {
                    Some(s) => s.session.variables(reference),
                    None if reference > 0 => self.session.get_variables_for_scope(reference),
                    None => self.session.get_variables(),
                };
                self.respond(request, Some(json!({ "variables": variables })));
            }

            "continue" | "next" | "stepIn" | "stepOut" => {
                let how = match request.command.as_str() {
                    "continue" => Resume::Continue,
                    "next" => Resume::Next,
                    "stepIn" => Resume::StepIn,
                    _ => Resume::StepOut,
                };
                match &self.skill {
                    Some(s) => {
                        let body = (how == Resume::Continue)
                            .then(|| json!({ "allThreadsContinued": true }));
                        self.respond(request, body);
                        if let Some(tx) = &s.resume {
                            s.session.resume(tx, how);
                        }
                    }
                    None => {
                        self.respond(request, None);
                        self.template_resume(how);
                    }
                }
            }

            "pause" => {
                if let Some(s) = &self.skill {
                    s.session.request_pause();
                }
                self.respond(request, None);
            }

            "evaluate" => {
                let eval: EvaluateArguments = match serde_json::from_value(args) {
                    Ok(e) => e,
                    Err(e) => {
                        self.fail(request, &format!("Invalid evaluate arguments: {e}"));
                        return true;
                    }
                };
                let result = match &self.skill {
                    Some(s) => s.session.evaluate(&eval.expression),
                    None => Some(self.template_evaluate(&eval.expression)),
                };
                match result {
                    Some(result) => self.respond(
                        request,
                        Some(json!({ "result": result, "variablesReference": 0 })),
                    ),
                    None => self.fail(
                        request,
                        &format!(
                            "`{}` has no value here: try $ARGUMENTS, $0, ${{CLAUDE_SKILL_DIR}}, output, listing or command",
                            eval.expression
                        ),
                    ),
                }
            }

            "terminate" => {
                self.respond(request, None);
                match &self.skill {
                    Some(s) => {
                        s.session.cancel(s.resume.as_ref());
                        s.session.terminate_once(&self.out);
                    }
                    None => self.out.event(Event::terminated()),
                }
            }

            "disconnect" => {
                match &self.skill {
                    Some(s) => {
                        s.session.cancel(s.resume.as_ref());
                        self.respond(request, None);
                    }
                    None => {
                        self.respond(request, None);
                        self.out.event(Event::terminated());
                    }
                }
                return false;
            }

            other => self.fail(request, &format!("Unknown command: {other}")),
        }
        true
    }

    // ----- Skills -----

    fn launch_skill(&mut self, launch: &LaunchArguments) -> Result<(), String> {
        let config = SkillConfig::from_launch(launch)?;
        info!("Debugging skill {}", config.skill_md.display());
        let session = Arc::new(SkillSession::load(config)?);
        let key = canonical(&session.config.skill_md);
        if let Some(lines) = self.pending.remove(&key) {
            session.set_breakpoints(&lines);
        }
        self.skill = Some(SkillDebug {
            session,
            resume: None,
        });
        Ok(())
    }

    fn set_breakpoints(&mut self, args: SetBreakpointsArguments) -> Vec<Breakpoint> {
        let lines: Vec<u32> = args.breakpoints.iter().map(|b| b.line).collect();
        let path = args.source.path.as_deref().map(Path::new);
        if let (Some(s), Some(path)) = (&self.skill, path) {
            if canonical(path) == canonical(&s.session.config.skill_md) {
                return s.session.set_breakpoints(&lines);
            }
        }
        if let Some(path) = path.filter(|p| skill::is_skill_file(p)) {
            // Before launch (or another skill): remember, and verify
            // against the file as it is on disk.
            let report = std::fs::read_to_string(path)
                .map(|src| {
                    skill::verify_breakpoints(&skill::steps(&skillsdbg_core::parse(&src)), &lines)
                })
                .unwrap_or_else(|_| {
                    lines
                        .iter()
                        .enumerate()
                        .map(|(i, &line)| Breakpoint {
                            id: Some(i as i64 + 1),
                            verified: false,
                            line: Some(line),
                            message: Some("Can't read this file".into()),
                        })
                        .collect()
                });
            self.pending.insert(canonical(path), lines);
            return report;
        }
        self.template_breakpoints(args)
    }

    // ----- Templates -----

    fn launch_template(&mut self, path: &Path, args: &LaunchArguments) -> Result<(), String> {
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("Failed to read file: {e}"))?;
        let context = if let Some(ctx) = args.context.clone() {
            ctx
        } else if let Some(ctx_file) = &args.context_file {
            let text = std::fs::read_to_string(ctx_file)
                .map_err(|e| format!("Failed to read context file: {e}"))?;
            serde_json::from_str(&text).map_err(|e| format!("Failed to parse context: {e}"))?
        } else {
            Value::Object(Default::default())
        };

        let session = &mut self.session;
        session.source_path = Some(path.to_path_buf());
        session.source_content = Some(content.clone());
        session.source_lines = content.lines().map(String::from).collect();
        session.context = context.clone();
        session.template_only = args.template_only;
        session.stop_on_entry = args.stop_on_entry;
        session.state = ExecutionState::NotStarted;
        session.current_step = 0;

        match skillsdbg_template::render(&content, &context) {
            Ok(render) => {
                info!("Template rendered: {} chars", render.output.len());
                let mut steps = vec![TraceStep::new(0, TraceStepKind::Plan)
                    .with_explanation("Starting template evaluation")];
                for (i, branch) in render.branches_taken.iter().enumerate() {
                    steps.push(
                        TraceStep::new((i + 1) as u32, TraceStepKind::Execution).with_explanation(
                            format!(
                                "Branch '{}': {} → {}",
                                branch.condition,
                                branch.evaluated_value.as_deref().unwrap_or("?"),
                                branch.branch_executed
                            ),
                        ),
                    );
                }
                for l in &render.loop_iterations {
                    steps.push(
                        TraceStep::new(steps.len() as u32, TraceStepKind::Execution)
                            .with_explanation(format!(
                                "Loop 'for {} in {}': {} iterations",
                                l.variable, l.collection, l.iteration_count
                            )),
                    );
                }
                steps.push(
                    TraceStep::new(steps.len() as u32, TraceStepKind::Summary)
                        .with_explanation("Template rendered successfully")
                        .with_partial_answer(&render.output),
                );
                session.trace = steps;
                session.render_result = Some(render);
            }
            Err(e) => {
                error!("Template render failed: {e}");
                session.trace = vec![TraceStep::new(0, TraceStepKind::Plan)
                    .with_explanation(format!("Template error: {e}"))];
            }
        }
        Ok(())
    }

    fn template_breakpoints(&mut self, args: SetBreakpointsArguments) -> Vec<Breakpoint> {
        let session = &mut self.session;
        session.breakpoints.clear();
        args.breakpoints
            .iter()
            .enumerate()
            .map(|(i, bp)| {
                session.breakpoints.push(BreakpointLocation {
                    line: bp.line,
                    condition: bp.condition.clone(),
                    node_id: None,
                });
                let verified = bp.line > 0 && bp.line <= session.source_lines.len() as u32;
                Breakpoint {
                    id: Some(i as i64 + 1),
                    verified,
                    line: Some(bp.line),
                    message: if !verified {
                        Some(format!("Line {} is outside source range", bp.line))
                    } else {
                        bp.condition.as_ref().map(|c| format!("Conditional: {c}"))
                    },
                }
            })
            .collect()
    }

    fn template_frames(&self) -> Vec<StackFrame> {
        let session = &self.session;
        let (line, name) = match &session.state {
            ExecutionState::Paused { line, reason } => (*line, reason.clone()),
            ExecutionState::Running => (
                session.current_line(),
                format!("Step {}", session.current_step),
            ),
            _ => (1, "Prompt".to_string()),
        };
        vec![StackFrame {
            id: 1,
            name,
            source: session.source_path.as_ref().map(|p| Source {
                name: p.file_name().map(|n| n.to_string_lossy().to_string()),
                path: Some(p.display().to_string()),
            }),
            line,
            column: 1,
        }]
    }

    fn template_resume(&mut self, how: Resume) {
        if how == Resume::Continue {
            let from = match self.session.state {
                ExecutionState::Paused { line, .. } => Some(line),
                _ => None,
            };
            self.session.state = ExecutionState::Running;
            let event = self.run_to_breakpoint_or_end(from);
            self.out.event(event);
            return;
        }
        let session = &mut self.session;
        if session.current_step < session.trace.len().saturating_sub(1) {
            session.current_step += 1;
            let line = session.current_line();
            session.state = ExecutionState::Paused {
                line,
                reason: "step".into(),
            };
            self.out.event(Event::stopped("step", 1, None));
        } else {
            session.state = ExecutionState::Stopped {
                reason: "completed".into(),
            };
            self.out.event(Event::terminated());
        }
    }

    fn template_evaluate(&self, expression: &str) -> String {
        let context = &self.session.context;
        let key = expression.strip_prefix("context.").unwrap_or(expression);
        if let Value::Object(map) = context {
            if let Some(value) = map.get(key) {
                return crate::format_value(value);
            }
        }
        format!("Unknown: {expression}")
    }

    /// Run the template trace until a breakpoint or the end, not stopping
    /// again on `from`, the line it is paused at.
    fn run_to_breakpoint_or_end(&mut self, from: Option<u32>) -> Event {
        let session = &mut self.session;
        while session.current_step < session.trace.len() {
            let line = session.current_line();
            if Some(line) != from && session.check_breakpoint(line) {
                session.state = ExecutionState::Paused {
                    line,
                    reason: "breakpoint".into(),
                };
                let info = session
                    .breakpoints
                    .iter()
                    .find(|bp| bp.line == line)
                    .and_then(|bp| bp.condition.as_ref())
                    .map(|c| format!("Hit conditional breakpoint: {c}"))
                    .unwrap_or_else(|| "Hit breakpoint".into());
                return Event::stopped("breakpoint", 1, Some(&info));
            }
            session.current_step += 1;
        }
        session.state = ExecutionState::Stopped {
            reason: "completed".into(),
        };
        if let Some(render) = &session.render_result {
            self.out.console("console", &format!("{}\n", render.output));
        }
        Event::terminated()
    }
}

impl Default for DebugServer {
    fn default() -> Self {
        Self::new()
    }
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
