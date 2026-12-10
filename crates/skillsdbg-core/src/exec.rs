//! Running one injected command the way Claude Code does: through bash (or
//! PowerShell), with stderr merged into the output, under a timeout that
//! takes down the whole process tree.

use serde::Serialize;
use std::io::Read;
use std::path::Path;
use std::process::{Command as Process, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Output kept per command; the rest is drained and dropped.
pub const MAX_OUTPUT: usize = 1 << 20;

/// Claude Code's default Bash tool timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

/// The shell that runs a skill's commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shell {
    Bash,
    PowerShell,
}

/// Pick the shell like Claude Code: `shell: powershell` uses PowerShell;
/// `shell: bash` without bash fails the invocation; anything else uses bash
/// when available, else PowerShell.
pub fn pick_shell(requested: Option<&str>) -> Result<Shell, String> {
    let bash = bash_path().is_some();
    match requested {
        Some("powershell") => Ok(Shell::PowerShell),
        Some("bash") if !bash => {
            Err("requires bash (`shell: bash` in frontmatter) but bash was not found".to_string())
        }
        _ if bash => Ok(Shell::Bash),
        _ => Ok(Shell::PowerShell),
    }
}

fn bash_path() -> Option<std::path::PathBuf> {
    if cfg!(windows) {
        // Git Bash is on PATH as `bash`.
        which("bash.exe").or_else(|| which("bash"))
    } else {
        ["/bin/bash", "/usr/bin/bash", "/usr/local/bin/bash"]
            .iter()
            .map(std::path::PathBuf::from)
            .find(|p| p.exists())
            .or_else(|| which("bash"))
    }
}

fn which(name: &str) -> Option<std::path::PathBuf> {
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|d| d.join(name))
            .find(|p| p.is_file())
    })
}

/// What happened to a command.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CommandStatus {
    NotRun,
    Ran { exit: i32, ms: u64 },
    TimedOut { ms: u64 },
    Failed { error: String },
}

impl CommandStatus {
    /// Whether this result fails `command` in `shell`. Exit 1 counts as a
    /// normal result only for the search and comparison commands Claude Code
    /// recognises; anything else non-zero fails.
    pub fn fails_in(&self, command: &str, shell: Shell) -> bool {
        match self {
            CommandStatus::Ran { exit: 0, .. } | CommandStatus::NotRun => false,
            CommandStatus::Ran { exit: 1, .. } => !benign_exit_one(command, shell),
            _ => true,
        }
    }

    /// [`CommandStatus::fails_in`] for the default bash shell.
    pub fn fails(&self, command: &str) -> bool {
        self.fails_in(command, Shell::Bash)
    }
}

/// Whether exit 1 from `command` means "no match / differs" rather than
/// failure. Applies to the command whose status the shell reports: the last
/// one in a pipeline or list.
pub fn benign_exit_one(command: &str, shell: Shell) -> bool {
    // With `&&`, `||`, `;` or several lines, any part could have produced the
    // exit status (`false && grep x`), so don't excuse it. A pipeline's status
    // is its last command's.
    let lists = command.contains("&&")
        || command.contains("||")
        || command.contains(';')
        || command.trim().contains('\n');
    if lists {
        return false;
    }
    let last = crate::permission::subcommands(command)
        .into_iter()
        .last()
        .unwrap_or_default();
    let words: Vec<&str> = last
        .split_whitespace()
        .skip_while(|w| w.contains('=') && !w.starts_with('-'))
        .collect();
    match (shell, words.as_slice()) {
        (_, ["git", sub, ..]) => matches!(*sub, "diff" | "grep"),
        (Shell::Bash, [first, ..]) => matches!(
            *first,
            "grep" | "rg" | "egrep" | "fgrep" | "find" | "diff" | "test" | "["
        ),
        (Shell::PowerShell, [first, ..]) => {
            matches!(*first, "grep" | "rg" | "egrep" | "fgrep" | "findstr")
        }
        (_, []) => false,
    }
}

/// The result of running a command.
#[derive(Debug, Clone)]
pub struct Ran {
    pub status: CommandStatus,
    /// stdout and stderr, interleaved as written (bounded by [`MAX_OUTPUT`]).
    pub output: String,
    pub truncated: bool,
}

/// Run `command` in `cwd` with `shell`, killing it and everything it started
/// after `timeout`.
pub fn run_command(command: &str, cwd: &Path, shell: Shell, timeout: Duration) -> Ran {
    run_command_cancellable(command, cwd, shell, timeout, None)
}

/// [`run_command`], also stopping (and killing the process tree) as soon as
/// `cancel` is set, e.g. when a debugger session ends.
pub fn run_command_cancellable(
    command: &str,
    cwd: &Path,
    shell: Shell,
    timeout: Duration,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Ran {
    let mut proc = match shell {
        Shell::PowerShell => {
            let mut p = Process::new(if cfg!(windows) { "powershell" } else { "pwsh" });
            p.args(["-NoProfile", "-NonInteractive", "-Command", command]);
            p
        }
        Shell::Bash => {
            let mut p = Process::new(bash_path().unwrap_or_else(|| "bash".into()));
            p.args(["-c", command]);
            p
        }
    };
    let failed = |error: String| Ran {
        status: CommandStatus::Failed { error },
        output: String::new(),
        truncated: false,
    };

    // One pipe for both streams, so the output reads as it would in a terminal.
    let (reader, writer) = match std::io::pipe() {
        Ok(p) => p,
        Err(e) => return failed(e.to_string()),
    };
    let writer2 = match writer.try_clone() {
        Ok(w) => w,
        Err(e) => return failed(e.to_string()),
    };
    proc.current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(writer2);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Its own process group, so a timeout can stop everything it started.
        proc.process_group(0);
    }

    let started = Instant::now();
    let mut child = match proc.spawn() {
        Ok(c) => c,
        Err(e) => return failed(format!("couldn't start the shell: {e}")),
    };
    // The parent's copies of the write end are gone (moved into `proc`).
    drop(proc);

    let buf = Arc::new(Mutex::new((Vec::new(), false)));
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    {
        let buf = Arc::clone(&buf);
        let mut reader = reader;
        std::thread::spawn(move || {
            let mut chunk = [0u8; 8192];
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let mut b = buf.lock().expect("output lock");
                        let room = MAX_OUTPUT.saturating_sub(b.0.len());
                        if n > room {
                            b.1 = true;
                        }
                        b.0.extend_from_slice(&chunk[..n.min(room)]);
                    }
                }
            }
            let _ = done_tx.send(());
        });
    }

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() >= timeout => break None,
            Ok(None) if cancel.is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed)) => {
                break None
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(_) => break None,
        }
    };
    let ms = started.elapsed().as_millis() as u64;
    // Give the output a moment to finish, then stop anything left behind
    // (background children holding the pipe open, or the timed-out tree).
    let drained = status.is_some() && done_rx.recv_timeout(Duration::from_millis(300)).is_ok();
    if !drained {
        kill_tree(&mut child);
        let _ = done_rx.recv_timeout(Duration::from_millis(500));
    }
    let _ = child.wait();

    let (bytes, truncated) = {
        let b = buf.lock().expect("output lock");
        (b.0.clone(), b.1)
    };
    let output = String::from_utf8_lossy(&bytes).into_owned();
    let status = match status {
        Some(s) => CommandStatus::Ran {
            exit: s.code().unwrap_or(-1),
            ms,
        },
        None => CommandStatus::TimedOut { ms },
    };
    Ran {
        status,
        output,
        truncated,
    }
}

#[cfg(unix)]
fn kill_tree(child: &mut std::process::Child) {
    // The child leads its own process group (see `process_group(0)`).
    let pgid = child.id() as i32;
    // SAFETY: killpg only sends a signal; a stale id fails harmlessly.
    unsafe {
        libc::killpg(pgid, libc::SIGKILL);
    }
    let _ = child.kill();
}

#[cfg(not(unix))]
fn kill_tree(child: &mut std::process::Child) {
    // taskkill /T ends the process and everything it started.
    let _ = Process::new("taskkill")
        .args(["/T", "/F", "/PID", &child.id().to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn merges_stderr_into_the_output() {
        let r = run_command(
            "echo out; echo err >&2; echo out2",
            &std::env::temp_dir(),
            Shell::Bash,
            Duration::from_secs(5),
        );
        assert_eq!(r.output, "out\nerr\nout2\n");
        assert!(matches!(r.status, CommandStatus::Ran { exit: 0, .. }));
    }

    #[test]
    fn timeout_kills_children_too() {
        let marker = std::env::temp_dir().join(format!("skillsdbg-child-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker);
        let cmd = format!("(sleep 1; touch {}) & sleep 5", marker.display());
        let started = Instant::now();
        let r = run_command(
            &cmd,
            &std::env::temp_dir(),
            Shell::Bash,
            Duration::from_millis(200),
        );
        assert!(matches!(r.status, CommandStatus::TimedOut { .. }));
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "returned promptly"
        );
        std::thread::sleep(Duration::from_millis(1300));
        assert!(!marker.exists(), "the background child was killed");
    }

    #[test]
    fn background_children_dont_hang_a_finished_command() {
        let started = Instant::now();
        let r = run_command(
            "sleep 5 & echo done",
            &std::env::temp_dir(),
            Shell::Bash,
            Duration::from_secs(10),
        );
        assert!(matches!(r.status, CommandStatus::Ran { exit: 0, .. }));
        assert_eq!(r.output.trim(), "done");
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn output_is_bounded() {
        let r = run_command(
            "head -c 3000000 /dev/zero",
            &std::env::temp_dir(),
            Shell::Bash,
            Duration::from_secs(10),
        );
        assert_eq!(r.output.len(), MAX_OUTPUT);
        assert!(r.truncated);
    }

    #[test]
    fn exit_one_rules_follow_the_docs() {
        let one = CommandStatus::Ran { exit: 1, ms: 0 };
        for ok in [
            "grep -c TODO src/*.rs",
            "git diff --quiet",
            "git log | grep fix",
            "test -f x",
            "find . -name x",
            "rg foo",
        ] {
            assert!(!one.fails(ok), "{ok}");
        }
        for bad in ["cmp a b", "ag foo", "jq -e .x f", "pgrep x", "npm test"] {
            assert!(one.fails(bad), "{bad}");
        }
        assert!(CommandStatus::Ran { exit: 2, ms: 0 }.fails("grep x"));
        assert!(one.fails_in("find . -name x", Shell::PowerShell));
        assert!(!one.fails_in("findstr x f", Shell::PowerShell));
    }
}
