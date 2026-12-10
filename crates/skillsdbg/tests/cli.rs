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
