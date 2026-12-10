//! The CLI end to end, on the demo skills in `examples/demo`, with an
//! isolated HOME so personal skills and logins don't leak in.

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::{Path, PathBuf};

fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/demo")
}

struct Env {
    home: tempfile::TempDir,
}

impl Env {
    fn new() -> Self {
        Self {
            home: tempfile::tempdir().unwrap(),
        }
    }

    fn cmd(&self, dir: &Path) -> Command {
        let mut c = Command::cargo_bin("skillsdbg").unwrap();
        c.current_dir(dir)
            .env("HOME", self.home.path())
            .env("SKILLSDBG_HOME", self.home.path().join(".skillsdbg"))
            .env("NO_COLOR", "1")
            .env("COLUMNS", "120")
            .env_remove("SKILLSDBG_API_KEY")
            .env_remove("ASP_API_KEY")
            .env_remove("ANTHROPIC_API_KEY")
            .env_remove("OPENAI_API_KEY");
        c
    }
}

#[test]
fn overview_lists_every_skill_and_fails_on_broken_ones() {
    let e = Env::new();
    e.cmd(&demo())
        .assert()
        .code(1)
        .stdout(predicate::str::contains("5 skills"))
        .stdout(predicate::str::contains("references/runbok.md"))
        .stdout(predicate::str::contains("fix-issue"))
        .stdout(predicate::str::contains("skillsdbg check deploy"));
}

#[test]
fn overview_json() {
    let e = Env::new();
    let out = e.cmd(&demo()).args(["--json"]).output().unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(doc["unreadable"].as_array().unwrap().is_empty());
    let deploy = doc["skills"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "deploy")
        .unwrap();
    assert_eq!(
        deploy["listed"], 0,
        "disable-model-invocation hides the listing"
    );
    assert!(deploy["errors"].as_u64().unwrap() >= 1);
}

#[test]
fn show_piped_prints_only_the_rendered_text() {
    let e = Env::new();
    e.cmd(&demo())
        .args(["show", "deploy", "prod"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("# Deploy to prod\n"))
        .stdout(predicate::str::contains("Region: $1\n"))
        .stdout(predicate::str::contains(
            "[[not run: git branch --show-current]]",
        ))
        .stdout(predicate::str::contains("scripts/deploy.sh prod $1"));
}

#[test]
fn show_json_is_a_trace() {
    let e = Env::new();
    let out = e
        .cmd(&demo())
        .args(["show", "fix-issue", "--json", "42"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let t: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(t["format"], "skillsdbg.trace/v1");
    assert_eq!(t["invocation"]["command"], "/fix-issue 42");
    assert_eq!(t["replacements"][0]["value"], "42");
    assert_eq!(t["replacements"][0]["kind"], "named");
    assert_eq!(t["commands"][0]["status"], "not_run");
}

#[test]
fn flags_after_arguments_and_dash_args() {
    let e = Env::new();
    e.cmd(&demo())
        .args(["show", "code-review", "--", "-v"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ARGUMENTS: -v"));
}

#[test]
fn exec_runs_commands_in_the_project_and_reports_aborts() {
    let e = Env::new();
    let proj = tempfile::tempdir().unwrap();
    let skill = proj.path().join(".claude/skills/a");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: a\ndescription: d. Use when testing.\nallowed-tools: Bash\n---\nHere: !`pwd`\nFail: !`exit 3`\nNever: !`echo never`\n",
    )
    .unwrap();
    let out = e
        .cmd(proj.path())
        .args(["show", "a", "--exec", "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "an aborting skill exits 1");
    let t: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let pwd = t["commands"][0]["output"]
        .as_str()
        .unwrap()
        .trim()
        .to_string();
    // Git Bash on Windows prints MSYS paths (`/c/...`); compare on Unix only.
    if cfg!(unix) {
        assert_eq!(
            std::fs::canonicalize(&pwd).unwrap(),
            std::fs::canonicalize(proj.path()).unwrap()
        );
    } else {
        let name = proj
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        assert!(pwd.ends_with(&name), "{pwd} isn't the project folder");
    }
    assert!(t["aborted"].as_str().unwrap().contains("exit 3"));
    assert_eq!(
        t["commands"][2]["status"], "not_run",
        "nothing runs after a failure"
    );
}

#[test]
fn unapproved_commands_abort_unless_auto_mode() {
    let e = Env::new();
    let proj = tempfile::tempdir().unwrap();
    let skill = proj.path().join(".claude/skills/a");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(
        skill.join("SKILL.md"),
        "---\nname: a\ndescription: d. Use when testing.\n---\nTests: !`npm test`\n",
    )
    .unwrap();
    e.cmd(proj.path())
        .args(["show", "a"])
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::contains("permission check failed"));
    e.cmd(proj.path())
        .args(["show", "a", "--auto-mode"])
        .assert()
        .success();
    // A project rule allows it.
    std::fs::create_dir_all(proj.path().join(".git")).unwrap();
    std::fs::write(
        proj.path().join(".claude/settings.json"),
        r#"{"permissions":{"allow":["Bash(npm test *)"]}}"#,
    )
    .unwrap();
    e.cmd(proj.path()).args(["show", "a"]).assert().success();
}

#[test]
fn share_dry_run_masks_every_field() {
    let e = Env::new();
    let out = e
        .cmd(&demo())
        .args([
            "share",
            "fix-issue",
            "--dry-run",
            "--",
            "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!text.contains("ghp_abcdef"), "{text}");
    assert!(text.contains("[redacted]"));
}

#[test]
fn check_text_github_and_exit_codes() {
    let e = Env::new();
    e.cmd(&demo())
        .args(["check", "deploy"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("error[broken-link]"))
        .stdout(predicate::str::contains(
            "Did you mean `references/runbook.md`?",
        ));
    e.cmd(&demo())
        .args(["check", "--format", "github"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains(
            "::error file=.claude/skills/deploy/SKILL.md,line=15,",
        ));
    e.cmd(&demo())
        .args(["check", "fix-issue"])
        .assert()
        .success();
    e.cmd(&demo())
        .args(["check", "--explain", "broken-link"])
        .assert()
        .success()
        .stdout(predicate::str::contains("doesn't exist"));
}

#[test]
fn new_skill_passes_check() {
    let e = Env::new();
    let proj = tempfile::tempdir().unwrap();
    e.cmd(proj.path())
        .args(["new", "Triage Bug"])
        .assert()
        .success();
    assert!(proj
        .path()
        .join(".claude/skills/triage-bug/SKILL.md")
        .is_file());
    e.cmd(proj.path())
        .args(["check", "triage-bug", "--strict"])
        .assert()
        .success();
    e.cmd(proj.path())
        .args(["new", "triage-bug"])
        .assert()
        .code(2);
}

#[test]
fn unknown_skill_suggests_the_nearest() {
    let e = Env::new();
    e.cmd(&demo())
        .args(["show", "deplyo"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("Did you mean `deploy`?"));
}

#[test]
fn share_without_an_account_explains_what_to_do() {
    let e = Env::new();
    e.cmd(&demo())
        .args(["share", "fix-issue", "--yes"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("skillsdbg login"));
    e.cmd(&demo()).args(["whoami"]).assert().code(1);
}

#[test]
fn help_groups_commands_by_outcome() {
    let e = Env::new();
    e.cmd(&demo())
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("See what the agent sees"))
        .stdout(predicate::str::contains("Optional AgentSkillsPro account"));
    e.cmd(&demo())
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            std::fs::copy(entry.path(), &dest).unwrap();
        }
    }
}

#[test]
fn check_fix_repairs_the_safe_findings_and_fix_all_the_rest() {
    let e = Env::new();
    let proj = tempfile::tempdir().unwrap();
    copy_dir(&demo(), proj.path());
    e.cmd(proj.path())
        .args(["check", "--fix"])
        .assert()
        .success()
        .stdout(predicate::str::contains("fixed[broken-link]"))
        .stdout(predicate::str::contains("fixed[command-relative-path]"));
    let deploy =
        std::fs::read_to_string(proj.path().join(".claude/skills/deploy/SKILL.md")).unwrap();
    assert!(deploy.contains("references/runbook.md"), "{deploy}");
    // The safe pass leaves behaviour changes alone...
    let pricing = proj.path().join(".claude/skills/pricing-faq/SKILL.md");
    let before = std::fs::read_to_string(&pricing).unwrap();
    let out = e
        .cmd(proj.path())
        .args(["check", "--format", "json"])
        .output()
        .unwrap();
    let reports: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let codes: Vec<&str> = reports
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|r| r["diagnostics"].as_array().unwrap())
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"dollar-number"), "{codes:?}");
    // ...which --fix-all applies.
    e.cmd(proj.path())
        .args(["check", "pricing-faq", "--fix-all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("fixed[dollar-number]"));
    assert_ne!(std::fs::read_to_string(&pricing).unwrap(), before);
    // Fixing again changes nothing.
    e.cmd(proj.path())
        .args(["check", "--fix"])
        .assert()
        .success()
        .stdout(predicate::str::contains("fixed[").not());
}

#[test]
fn setup_installs_the_skill_for_claude_and_codex() {
    let e = Env::new();
    let proj = tempfile::tempdir().unwrap();
    e.cmd(proj.path())
        .args(["setup", "--dry-run"])
        .assert()
        .success();
    assert!(
        !proj.path().join(".claude").exists(),
        "dry run writes nothing"
    );
    e.cmd(proj.path())
        .arg("setup")
        .assert()
        .success()
        .stdout(predicate::str::contains("claude mcp add skillsdbg"))
        .stdout(predicate::str::contains("codex mcp add skillsdbg"));
    for base in [".claude/skills", ".agents/skills"] {
        assert!(proj.path().join(base).join("skillsdbg/SKILL.md").is_file());
    }
    e.cmd(proj.path())
        .args(["check", "--strict"])
        .assert()
        .success();
    e.cmd(proj.path())
        .arg("setup")
        .assert()
        .success()
        .stdout(predicate::str::contains("up to date"));
}

#[test]
fn mcp_over_stdio() {
    let e = Env::new();
    let proj = tempfile::tempdir().unwrap();
    copy_dir(&demo(), proj.path());
    let input = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"skillsdbg_check","arguments":{}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"skillsdbg_fix","arguments":{}}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"skillsdbg_render","arguments":{"skill":"fix-issue","args":"123"}}}"#,
    ]
    .join("\n");
    let out = e
        .cmd(proj.path())
        .arg("mcp")
        .write_stdin(input)
        .output()
        .unwrap();
    assert!(out.status.success());
    let replies: Vec<serde_json::Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies.len(), 5, "no reply to the notification");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "skillsdbg");
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 6);
    assert_eq!(replies[2]["result"]["structuredContent"]["errors"], 2);
    assert_eq!(replies[3]["result"]["structuredContent"]["errors"], 0);
    let text = replies[4]["result"]["structuredContent"]["output"]["text"]
        .as_str()
        .unwrap();
    assert!(text.contains("123"), "{text}");
}
