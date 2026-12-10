//! The adapter end to end over the Debug Adapter Protocol wire format, the
//! way VS Code drives it: framed requests in, responses and events out.

use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{json, Value};
use skillsdbg_dap::DebugServer;

/// Requests in: a `BufRead` fed from a channel.
struct Input {
    rx: Receiver<Vec<u8>>,
    buf: Vec<u8>,
    pos: usize,
}

impl Read for Input {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let avail = self.fill_buf()?;
        let n = avail.len().min(out.len());
        out[..n].copy_from_slice(&avail[..n]);
        self.consume(n);
        Ok(n)
    }
}

impl BufRead for Input {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        if self.pos >= self.buf.len() {
            match self.rx.recv() {
                Ok(b) => {
                    self.buf = b;
                    self.pos = 0;
                }
                Err(_) => return Ok(&[]),
            }
        }
        Ok(&self.buf[self.pos..])
    }

    fn consume(&mut self, n: usize) {
        self.pos += n;
    }
}

/// Messages out: parsed and passed on one at a time.
struct Output {
    buf: Vec<u8>,
    tx: Sender<Value>,
}

impl Write for Output {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        while let Some(end) = self.buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let header = String::from_utf8_lossy(&self.buf[..end]).to_string();
            let len: usize = header
                .trim_start_matches("Content-Length:")
                .trim()
                .parse()
                .expect("Content-Length");
            if self.buf.len() < end + 4 + len {
                break;
            }
            let body: Vec<u8> = self.buf.drain(..end + 4 + len).skip(end + 4).collect();
            let _ = self
                .tx
                .send(serde_json::from_slice(&body).expect("JSON message"));
        }
        Ok(())
    }
}

struct Client {
    tx: Option<Sender<Vec<u8>>>,
    rx: Receiver<Value>,
    seq: i64,
    /// Every message received, in order.
    seen: Vec<Value>,
    server: Option<JoinHandle<()>>,
}

impl Client {
    fn start() -> Self {
        let (in_tx, in_rx) = mpsc::channel();
        let (out_tx, out_rx) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let mut server = DebugServer::with_writer(Box::new(Output {
                buf: Vec::new(),
                tx: out_tx,
            }));
            server.serve(Input {
                rx: in_rx,
                buf: Vec::new(),
                pos: 0,
            });
        });
        Client {
            tx: Some(in_tx),
            rx: out_rx,
            seq: 0,
            seen: Vec::new(),
            server: Some(server),
        }
    }

    fn next(&mut self) -> Value {
        let m = self
            .rx
            .recv_timeout(Duration::from_secs(30))
            .unwrap_or_else(|_| panic!("timed out; got so far: {:#?}", self.seen));
        self.seen.push(m.clone());
        m
    }

    /// Send a request and wait for its response.
    fn request(&mut self, command: &str, arguments: Value) -> Value {
        self.seq += 1;
        let seq = self.seq;
        let body =
            json!({ "seq": seq, "type": "request", "command": command, "arguments": arguments })
                .to_string();
        let frame = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        self.tx.as_ref().unwrap().send(frame.into_bytes()).unwrap();
        loop {
            let m = self.next();
            if m["type"] == "response" && m["request_seq"] == seq {
                return m;
            }
        }
    }

    fn ok(&mut self, command: &str, arguments: Value) -> Value {
        let r = self.request(command, arguments);
        assert_eq!(r["success"], true, "{command} failed: {r}");
        r["body"].clone()
    }

    fn event(&mut self, name: &str) -> Value {
        if let Some(e) = self
            .seen
            .iter()
            .find(|m| m["event"] == name && m["_taken"].is_null())
        {
            let e = e.clone();
            self.take(&e);
            return e;
        }
        loop {
            let m = self.next();
            if m["event"] == name {
                self.take(&m);
                return m;
            }
        }
    }

    /// Mark an event as handled, so `event` waits for the next one.
    fn take(&mut self, e: &Value) {
        if let Some(m) = self.seen.iter_mut().find(|m| *m == e) {
            m["_taken"] = json!(true);
        }
    }

    fn console(&self, category: &str) -> String {
        self.seen
            .iter()
            .filter(|m| m["event"] == "output" && m["body"]["category"] == category)
            .map(|m| m["body"]["output"].as_str().unwrap_or("").to_string())
            .collect()
    }

    fn variables(&mut self, scope: &str) -> Vec<Value> {
        let scopes = self.ok("scopes", json!({ "frameId": 1 }));
        let reference = scopes["scopes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["name"] == scope)
            .unwrap_or_else(|| panic!("no scope {scope}: {scopes}"))["variablesReference"]
            .clone();
        let body = self.ok("variables", json!({ "variablesReference": reference }));
        body["variables"].as_array().unwrap().clone()
    }

    fn finish(mut self) {
        let r = self.request("disconnect", json!({}));
        assert_eq!(r["success"], true);
        self.tx = None;
        self.server.take().unwrap().join().unwrap();
    }
}

fn value<'a>(vars: &'a [Value], name: &str) -> &'a str {
    vars.iter()
        .find(|v| v["name"] == name)
        .unwrap_or_else(|| panic!("no variable {name}: {vars:#?}"))["value"]
        .as_str()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args([
            "-c",
            "user.name=skillsdbg",
            "-c",
            "user.email=skillsdbg@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// A project with history since `v1.0`, so `git log v1.0..HEAD` works.
fn project_with_history() -> Option<tempfile::TempDir> {
    let t = tempfile::tempdir().ok()?;
    let dir = t.path();
    let ok = git(dir, &["init", "-q"])
        && git(dir, &["commit", "-q", "--allow-empty", "-m", "feat: first"])
        && git(dir, &["tag", "v1.0"])
        && git(dir, &["commit", "-q", "--allow-empty", "-m", "fix: second"]);
    ok.then_some(t)
}

fn demo_skill() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/demo/.claude/skills/release-notes")
}

#[cfg(unix)]
#[test]
fn stops_on_a_command_breakpoint_and_reports_the_abort() {
    let skill = demo_skill();
    let skill_md = skill.join("SKILL.md");
    let Ok(source) = std::fs::read_to_string(&skill_md) else {
        eprintln!("skipped: no demo skill at {}", skill_md.display());
        return;
    };
    let Some(project) = project_with_history() else {
        eprintln!("skipped: git isn't available");
        return;
    };
    // The command that runs a skill script by relative path (line 16).
    let line = source
        .lines()
        .position(|l| l.contains("group_commits.py"))
        .expect("the demo runs scripts/group_commits.py") as u32
        + 1;
    assert_eq!(line, 16);

    let mut c = Client::start();
    let caps = c.ok(
        "initialize",
        json!({ "adapterID": "skillsdbg", "linesStartAt1": true }),
    );
    assert_eq!(caps["supportsConfigurationDoneRequest"], true);
    c.event("initialized");
    c.ok(
        "launch",
        json!({
            "type": "skillsdbg", "request": "launch", "name": "Step through skill",
            "__sessionId": "0b5c", "skill": skill.display().to_string(), "args": "v1.0",
            "exec": true, "cwd": project.path().display().to_string(), "stopOnEntry": false,
            // What the extension also sends for older adapters.
            "program": skill_md.display().to_string(), "skillArgs": "v1.0",
            "noCommands": false, "templateOnly": true
        }),
    );
    let bps = c.ok(
        "setBreakpoints",
        json!({ "source": { "path": skill_md.display().to_string() }, "breakpoints": [{ "line": line }] }),
    );
    assert_eq!(bps["breakpoints"][0]["verified"], true, "{bps}");
    c.ok("configurationDone", json!({}));

    let stopped = c.event("stopped");
    assert_eq!(stopped["body"]["reason"], "breakpoint", "{stopped}");
    let threads = c.ok("threads", json!({}));
    assert_eq!(threads["threads"][0]["name"], "skill");
    let stack = c.ok("stackTrace", json!({ "threadId": 1 }));
    let frame = &stack["stackFrames"][0];
    assert_eq!(frame["line"], line, "{stack}");
    assert_eq!(frame["source"]["name"], "SKILL.md");

    let command = c.variables("Command");
    assert_eq!(
        value(&command, "command"),
        "\"python3 scripts/group_commits.py v1.0\""
    );
    assert_eq!(value(&command, "state"), "about to run");
    // `python3 *` is in its allowed-tools.
    assert_eq!(value(&command, "permission"), "allowed");
    assert!(value(&command, "will run").starts_with("yes"));
    let args = c.variables("Arguments");
    assert_eq!(value(&args, "$0"), "\"v1.0\"");
    let results = c.variables("Results so far");
    assert_eq!(results.len(), 1, "{results:#?}");
    assert!(
        results[0]["value"]
            .as_str()
            .unwrap()
            .starts_with("✓ exit 0"),
        "git log should work in the project: {results:#?}"
    );
    let placeholders = c.variables("Placeholders");
    assert_eq!(value(&placeholders, "line 8: $0"), "\"v1.0\"");
    let vars = c.variables("Variables");
    assert!(value(&vars, "${CLAUDE_SKILL_DIR}").contains("release-notes"));
    assert!(!c.variables("Diagnostics").is_empty());

    let eval = c.ok("evaluate", json!({ "expression": "$0", "context": "repl" }));
    assert_eq!(eval["result"], "v1.0");
    let eval = c.ok(
        "evaluate",
        json!({ "expression": "output", "context": "repl" }),
    );
    assert!(eval["result"]
        .as_str()
        .unwrap()
        .contains("# Release notes since v1.0"));
    assert!(eval["result"].as_str().unwrap().contains("fix: second"));

    c.ok("continue", json!({ "threadId": 1 }));
    c.event("terminated");
    let errors = c.console("stderr");
    assert!(errors.contains("Shell command failed"), "{errors}");
    assert!(errors.contains("group_commits.py"), "{errors}");
    assert!(errors.contains("(exit 2)"), "{errors}");
    // The script isn't in the project: python's error is part of the
    // command's output (stdout and stderr together), streamed as it ran.
    let output = c.console("stdout");
    assert!(output.contains("fix: second"), "{output}");
    assert!(output.contains("group_commits.py"), "{output}");
    let log = c.console("console");
    assert!(log.contains("What the model would have read"), "{log}");
    assert!(log.contains("Not included: references/style.md"), "{log}");
    c.finish();
}

#[test]
fn template_debugging_still_works() {
    let t = tempfile::tempdir().unwrap();
    let file = t.path().join("greet.prompt.rtpl");
    std::fs::write(&file, "Hello {{ name }}!\n").unwrap();

    let mut c = Client::start();
    c.ok("initialize", json!({ "adapterID": "skillsdbg" }));
    c.ok(
        "launch",
        json!({ "program": file.display().to_string(), "context": { "name": "Ada" }, "__sessionId": "x" }),
    );
    let bps = c.ok(
        "setBreakpoints",
        json!({ "source": { "path": file.display().to_string() }, "breakpoints": [{ "line": 1 }] }),
    );
    assert_eq!(bps["breakpoints"][0]["verified"], true);
    c.ok("configurationDone", json!({}));
    c.event("stopped");
    assert_eq!(
        c.ok("threads", json!({}))["threads"][0]["name"],
        "Prompt Execution"
    );
    let context = c.variables("Context");
    assert_eq!(value(&context, "name"), "\"Ada\"");
    let eval = c.ok("evaluate", json!({ "expression": "name" }));
    assert_eq!(eval["result"], "\"Ada\"");
    c.ok("continue", json!({ "threadId": 1 }));
    c.event("terminated");
    assert!(c.console("console").contains("Hello Ada!"));
    c.finish();
}

#[test]
fn launch_errors_are_reported() {
    let mut c = Client::start();
    c.ok("initialize", json!({ "adapterID": "skillsdbg" }));
    let r = c.request("launch", json!({ "skill": "/no/such/skill" }));
    assert_eq!(r["success"], false);
    assert!(r["message"].as_str().unwrap().contains("No skill"), "{r}");
    let r = c.request("launch", json!({}));
    assert_eq!(r["success"], false);
    c.finish();
}
