use super::*;
use std::fs;

const DEPLOY: &str = "---
name: deploy
description: Deploy the app. Use when asked to deploy.
argument-hint: [environment] [region]
allowed-tools: Read
tools: Grep
---

# Deploy to $0

Region: $1 in ${CLAUDE_SKILL_DIR}/scripts/deploy.sh

Status: !`gh pr status`

Read [the runbook](references/runbok.md#steps).
";

/// A skill folder `deploy/` with a runbook and a script.
fn folder() -> (tempfile::TempDir, PathBuf) {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("deploy");
    fs::create_dir_all(dir.join("references")).unwrap();
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::write(
        dir.join("references/runbook.md"),
        "# Runbook\n\nStep one.\n",
    )
    .unwrap();
    fs::write(dir.join("scripts/deploy.sh"), "echo deploy\n").unwrap();
    fs::write(dir.join("scripts/run.py"), "print(1)\n").unwrap();
    (t, dir)
}

/// Source with `‸` marking the cursor.
fn cursor(src: &str) -> (Skill, Position) {
    let i = src.find('‸').expect("cursor marker");
    let text = src.replacen('‸', "", 1);
    let pos = Lines::new(&text).position(i);
    (skillsdbg_core::parse(&text), pos)
}

fn hover_text(skill: &Skill, dir: Option<&Path>, line: u32, col: u32) -> String {
    hover_with(skill, dir, &Rules::default(), line, col)
}

fn hover_with(skill: &Skill, dir: Option<&Path>, rules: &Rules, line: u32, col: u32) -> String {
    match hover(skill, dir, rules, Position::new(line, col)).map(|h| h.contents) {
        Some(HoverContents::Markup(m)) => m.value,
        other => panic!("no markdown hover at {line}:{col}: {other:?}"),
    }
}

fn labels(items: &[CompletionItem]) -> Vec<&str> {
    items.iter().map(|i| i.label.as_str()).collect()
}

fn edit_of(item: &CompletionItem) -> &TextEdit {
    match item.text_edit.as_ref().unwrap() {
        CompletionTextEdit::Edit(e) => e,
        other => panic!("{other:?}"),
    }
}

fn apply(text: &str, edits: &[TextEdit]) -> String {
    let lines = Lines::new(text);
    let offset = |p: Position| {
        let start: usize = (0..p.line).map(|n| lines.line(n).len() + 1).sum();
        // Our fixtures have no `\r`.
        start + byte_col(lines.line(p.line), p.character)
    };
    let mut edits: Vec<_> = edits.to_vec();
    edits.sort_by_key(|e| std::cmp::Reverse((e.range.start.line, e.range.start.character)));
    let mut out = text.to_string();
    for e in edits {
        out.replace_range(offset(e.range.start)..offset(e.range.end), &e.new_text);
    }
    out
}

fn codes(text: &str, dir: Option<&Path>) -> Vec<&'static str> {
    skillsdbg_core::check(&skillsdbg_core::parse(text), dir)
        .iter()
        .map(|d| d.code)
        .collect()
}

fn uri() -> Url {
    Url::parse("file:///x/deploy/SKILL.md").unwrap()
}

/// The code actions offered on the finding `code`.
fn actions_for(text: &str, dir: Option<&Path>, code: &str) -> Vec<CodeAction> {
    let skill = skillsdbg_core::parse(text);
    let findings = skillsdbg_core::check(&skill, dir);
    let d = findings
        .iter()
        .find(|d| d.code == code)
        .unwrap_or_else(|| panic!("no {code} in {findings:#?}"));
    code_actions(std::slice::from_ref(d), dir, &uri(), range(d.span))
}

/// Apply the code action for `code` and return the new text.
fn fixed(text: &str, dir: Option<&Path>, code: &str) -> String {
    let actions = actions_for(text, dir, code);
    assert_eq!(actions.len(), 1, "one fix for {code}: {actions:#?}");
    let edits = &actions[0].edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri()];
    apply(text, edits)
}

#[test]
fn detects_skill_documents() {
    let url = |p: &str| Url::parse(p).unwrap();
    assert!(is_skill_document(&url("file:///x/deploy/SKILL.md"), ""));
    assert!(is_skill_document(&url("file:///x/deploy/skill.md"), "# hi"));
    assert!(is_skill_document(
        &url("file:///x/notes.md"),
        "---\nname: a\ndescription: b\n---\n"
    ));
    assert!(!is_skill_document(
        &url("file:///x/notes.md"),
        "---\ntitle: a\n---\n"
    ));
    assert!(!is_skill_document(
        &url("file:///x/a.prompt.rtpl"),
        "---\nname: a\ndescription: b\n---\n"
    ));
    // A file URL needs a drive letter to be a path on Windows.
    let (skill_url, dir) = if cfg!(windows) {
        (
            "file:///C:/x/deploy/SKILL.md",
            PathBuf::from("C:\\x\\deploy"),
        )
    } else {
        ("file:///x/deploy/SKILL.md", PathBuf::from("/x/deploy"))
    };
    assert_eq!(skill_dir(&url(skill_url)), Some(dir));
    assert_eq!(skill_dir(&url("untitled:Untitled-1")), None);
}

#[test]
fn diagnostics_carry_code_range_and_help() {
    let (_t, dir) = folder();
    let skill = skillsdbg_core::parse(DEPLOY);
    let findings = skillsdbg_core::check(&skill, Some(&dir));
    let diags: Vec<Diagnostic> = findings.iter().map(|d| to_lsp(d, Some(&dir))).collect();
    let find = |code: &str| {
        diags
            .iter()
            .find(|d| d.code == Some(NumberOrString::String(code.into())))
            .unwrap_or_else(|| panic!("no {code}: {diags:#?}"))
    };
    let broken = find("broken-link");
    assert_eq!(broken.severity, Some(DiagnosticSeverity::ERROR));
    assert_eq!(broken.source.as_deref(), Some("skillsdbg"));
    assert_eq!(broken.range.start, Position::new(14, 19));
    assert!(broken
        .message
        .ends_with("\nhelp: Did you mean `references/runbook.md`?"));
    assert_eq!(
        find("unknown-field").tags,
        Some(vec![DiagnosticTag::UNNECESSARY])
    );
    assert_eq!(
        find("unquoted-brackets").severity,
        Some(DiagnosticSeverity::WARNING)
    );
    assert_eq!(
        find("command-not-preapproved").severity,
        Some(DiagnosticSeverity::WARNING)
    );
    // A fix without help is named on its own line.
    let unnamed = skillsdbg_core::parse("---\ndescription: d\n---\nx\n");
    let missing = skillsdbg_core::check(&unnamed, Some(&dir));
    let name = to_lsp(
        missing.iter().find(|d| d.code == "missing-name").unwrap(),
        Some(&dir),
    );
    assert!(
        name.message.ends_with("\nquick fix: Add `name: deploy`"),
        "{}",
        name.message
    );
    let orphan = find("orphan-file");
    let related = orphan.related_information.as_ref().unwrap();
    assert!(related[0]
        .location
        .uri
        .path()
        .ends_with("/deploy/references/runbook.md"));
}

#[test]
fn hover_on_frontmatter_keys() {
    let (_t, dir) = folder();
    let skill = skillsdbg_core::parse(DEPLOY);
    let d = hover_text(&skill, Some(&dir), 2, 3);
    assert!(
        d.contains("**`description`** · Agent Skills standard · required"),
        "{d}"
    );
    assert!(
        d.contains("- deploy: Deploy the app. Use when asked to deploy."),
        "{d}"
    );
    assert!(d.contains("tokens"), "{d}");
    assert!(d.contains("only this line until the skill runs"), "{d}");

    let a = hover_text(&skill, Some(&dir), 4, 2);
    assert!(a.contains("Pre-approves 0 of 1"), "{a}");
    assert!(a.contains("not `gh pr status`"), "{a}");

    let e = hover_text(&skill, Some(&dir), 3, 2);
    assert!(e.contains("Claude Code only · optional"), "{e}");

    let t = hover_text(&skill, Some(&dir), 5, 1);
    assert!(t.contains("Did you mean `allowed-tools`?"), "{t}");

    let hidden = skillsdbg_core::parse(
        "---\nname: a\ndescription: d\ndisable-model-invocation: true\n---\nx\n",
    );
    assert!(hover_text(&hidden, None, 2, 1).contains("never sees this skill"));
}

#[test]
fn hover_on_placeholders_commands_and_links() {
    let (_t, dir) = folder();
    let skill = skillsdbg_core::parse(DEPLOY);

    let zero = hover_text(&skill, Some(&dir), 8, 13);
    assert!(
        zero.contains("the first argument after `/deploy`"),
        "{zero}"
    );
    assert!(zero.contains("`environment`"), "{zero}");
    let one = hover_text(&skill, Some(&dir), 10, 9);
    assert!(
        one.contains("second argument") && one.contains("`region`"),
        "{one}"
    );
    // A missing indexed argument stays as written.
    assert!(one.contains("**stays `$1`** as written"), "{one}");
    assert!(one.contains("`ARGUMENTS: …`"), "{one}");

    let var = hover_text(&skill, Some(&dir), 10, 17);
    assert!(var.contains(&render::slash(&dir)), "{var}");
    let path = hover_text(&skill, Some(&dir), 10, 40);
    assert!(
        path.contains("deploy.sh") && path.contains("tokens"),
        "{path}"
    );

    let cmd = hover_text(&skill, Some(&dir), 12, 12);
    assert!(cmd.contains("before the model reads the skill"), "{cmd}");
    assert!(cmd.contains("stdout and stderr together"), "{cmd}");
    assert!(cmd.contains("Permission check: **not allowed**"), "{cmd}");
    assert!(
        cmd.contains("would abort the skill outside auto mode"),
        "{cmd}"
    );
    assert!(cmd.contains("Bash(gh pr *)"), "{cmd}");

    let link = hover_text(&skill, Some(&dir), 14, 25);
    assert!(link.contains("**Missing:**"), "{link}");
    assert!(
        link.contains("Did you mean `references/runbook.md`?"),
        "{link}"
    );

    let ok = skillsdbg_core::parse("---\nname: a\ndescription: d\nallowed-tools: Bash(git status *)\n---\nSee [r](references/runbook.md) and !`git status --short`\n");
    let l = hover_text(&ok, Some(&dir), 5, 8);
    assert!(l.contains("runbook.md") && l.contains("~"), "{l}");
    assert!(hover_text(&ok, Some(&dir), 5, 40).contains("Permission check: **allowed**"));

    // Plain prose has no hover.
    assert!(hover(&skill, Some(&dir), &Rules::default(), Position::new(10, 2)).is_none());
}

#[test]
fn hover_follows_the_substitution_rules() {
    let src = "---\nname: a\ndescription: d\narguments: [env]\n---\nPrice: \\$1.00 for $env in \\${CLAUDE_SESSION_ID}\nRun !`echo $0`\n";
    let skill = skillsdbg_core::parse(src);
    let escaped = hover_text(&skill, None, 5, 8);
    assert!(escaped.contains("literal text"), "{escaped}");
    assert!(escaped.contains("the model reads `$1`"), "{escaped}");
    let named = hover_text(&skill, None, 5, 19);
    assert!(named.contains("**Empty** when there are fewer"), "{named}");
    let var = hover_text(&skill, None, 5, 30);
    assert!(var.contains("A backslash doesn't stop a variable"), "{var}");
    let in_cmd = hover_text(&skill, None, 6, 12);
    assert!(in_cmd.contains("quoted or not"), "{in_cmd}");
}

#[test]
fn hover_reports_the_permission_verdict_with_settings() {
    let skill = skillsdbg_core::parse(DEPLOY);
    let allow = Rules {
        allow: vec!["Bash(gh pr *)".into()],
        sources: vec!["/p/.claude/settings.json".into()],
        ..Default::default()
    };
    let cmd = hover_with(&skill, None, &allow, 12, 12);
    assert!(cmd.contains("Permission check: **allowed**"), "{cmd}");
    assert!(cmd.contains("`/p/.claude/settings.json`"), "{cmd}");
    let deny = Rules {
        deny: vec!["Bash(gh *)".into()],
        ..Default::default()
    };
    let cmd = hover_with(&skill, None, &deny, 12, 12);
    assert!(
        cmd.contains("**denied**") && cmd.contains("`Bash(gh *)`"),
        "{cmd}"
    );
    let ask = Rules {
        ask: vec!["Bash(gh pr *)".into()],
        ..Default::default()
    };
    assert!(hover_with(&skill, None, &ask, 12, 12).contains("can't ask"));

    // Rules loaded from the project's settings.
    let t = tempfile::tempdir().unwrap();
    let proj = t.path();
    fs::create_dir_all(proj.join(".git")).unwrap();
    fs::create_dir_all(proj.join(".claude/skills/deploy")).unwrap();
    fs::write(
        proj.join(".claude/settings.json"),
        r#"{"permissions":{"allow":["Bash(gh pr *)"]}}"#,
    )
    .unwrap();
    let rules = Rules::load(&proj.join(".claude/skills/deploy"), None);
    assert!(hover_with(&skill, None, &rules, 12, 12).contains("**allowed**"));
}

#[test]
fn completes_frontmatter_keys() {
    let (_t, dir) = folder();
    let (skill, pos) = cursor("---\nname: deploy\nde‸\n---\nbody\n");
    let items = completion(&skill, Some(&dir), pos);
    let l = labels(&items);
    assert!(
        l.contains(&"description") && l.contains(&"allowed-tools"),
        "{l:?}"
    );
    assert!(!l.contains(&"name"), "{l:?}");
    let desc = items.iter().find(|i| i.label == "description").unwrap();
    assert_eq!(edit_of(desc).range, Range::new(Position::new(2, 0), pos));
    assert!(edit_of(desc).new_text.starts_with("description: "));
    assert_eq!(desc.insert_text_format, Some(InsertTextFormat::SNIPPET));
    let effort = items.iter().find(|i| i.label == "effort").unwrap();
    assert_eq!(
        edit_of(effort).new_text,
        "effort: ${1|low,medium,high,xhigh,max|}"
    );
    assert_eq!(effort.detail.as_deref(), Some("Claude Code only"));

    // A new file without a closing `---` yet.
    let (skill, pos) = cursor("---\n‸");
    assert!(labels(&completion(&skill, None, pos)).contains(&"name"));

    // No frontmatter at all: offer one.
    let (skill, pos) = cursor("‸");
    let items = completion(&skill, Some(&dir), pos);
    assert_eq!(labels(&items), vec!["---"]);
    assert!(edit_of(&items[0]).new_text.contains("name: ${1:deploy}"));
}

#[test]
fn completes_frontmatter_values() {
    let (skill, pos) = cursor("---\nname: a\neffort: ‸\n---\nx\n");
    assert_eq!(
        labels(&completion(&skill, None, pos)),
        vec!["low", "medium", "high", "xhigh", "max"]
    );
    let (skill, pos) = cursor("---\nname: a\ncontext:‸\n---\nx\n");
    let items = completion(&skill, None, pos);
    assert_eq!(labels(&items), vec!["fork"]);
    assert_eq!(edit_of(&items[0]).new_text, " fork");
    let (skill, pos) = cursor("---\nuser-invocable: f‸\n---\nx\n");
    let items = completion(&skill, None, pos);
    assert_eq!(labels(&items), vec!["true", "false"]);
    assert_eq!(edit_of(&items[1]).range.start, Position::new(1, 16));

    // Tools: what the commands need first, then the built-ins not yet listed.
    let (skill, pos) = cursor(
        "---\nname: a\nallowed-tools: Read ‸\n---\nRun !`npm test` and !`git status --short`\n",
    );
    let items = completion(&skill, None, pos);
    let l = labels(&items);
    assert_eq!(l[0], "Bash(npm test *)");
    assert!(!l.contains(&"Bash(git status *)"), "read-only: {l:?}");
    assert!(
        l.contains(&"Bash(…)") && l.contains(&"Grep") && !l.contains(&"Read"),
        "{l:?}"
    );
    let mut sorted = items.clone();
    sorted.sort_by(|a, b| a.sort_text.cmp(&b.sort_text));
    assert_eq!(sorted[0].label, "Bash(npm test *)");

    let (skill, pos) = cursor("---\nname: a\nallowed-tools:\n  - Gr‸\n---\nx\n");
    let items = completion(&skill, None, pos);
    let grep = items.iter().find(|i| i.label == "Grep").unwrap();
    assert_eq!(edit_of(grep).range.start, Position::new(3, 4));

    let (skill, pos) = cursor("---\nname: a\nallowed-tools: Bash(git st‸\n---\nx\n");
    assert!(completion(&skill, None, pos).is_empty());
    let (skill, pos) = cursor("---\nname: a\ndescription: Does ‸\n---\nx\n");
    assert!(completion(&skill, None, pos).is_empty());
}

#[test]
fn completes_placeholders_in_the_body() {
    let (_t, dir) = folder();
    let (skill, pos) =
        cursor("---\nname: fix\ndescription: d\narguments: [issue, branch]\n---\nFix $‸ now\n");
    let items = completion(&skill, Some(&dir), pos);
    let l = labels(&items);
    for want in [
        "$ARGUMENTS",
        "$0",
        "$1",
        "$issue",
        "$branch",
        "${CLAUDE_SKILL_DIR}",
        "${CLAUDE_SESSION_ID}",
    ] {
        assert!(l.contains(&want), "{want} missing from {l:?}");
    }
    assert_eq!(
        edit_of(&items[0]).range,
        Range::new(Position::new(5, 4), pos)
    );
    let skill_dir_item = items
        .iter()
        .find(|i| i.label == "${CLAUDE_SKILL_DIR}")
        .unwrap();
    assert_eq!(
        skill_dir_item.detail.as_deref(),
        Some(render::slash(&dir).as_str())
    );
    let zero = items.iter().find(|i| i.label == "$0").unwrap();
    assert_eq!(zero.detail.as_deref(), Some("first argument (`$issue`)"));

    // An auto-closed brace is replaced too.
    let (skill, pos) = cursor("---\nname: a\ndescription: d\n---\nAt ${CL‸}\n");
    let items = completion(&skill, None, pos);
    let var = items
        .iter()
        .find(|i| i.label == "${CLAUDE_SKILL_DIR}")
        .unwrap();
    assert_eq!(
        edit_of(var).range,
        Range::new(Position::new(4, 3), Position::new(4, 8))
    );

    // Not after a backslash, and not in prose.
    let (skill, pos) = cursor("---\nname: a\ndescription: d\n---\nCosts \\$‸\n");
    assert!(completion(&skill, None, pos).is_empty());
    let (skill, pos) = cursor("---\nname: a\ndescription: d\n---\nJust text‸\n");
    assert!(completion(&skill, None, pos).is_empty());
}

#[test]
fn completes_file_paths() {
    let (_t, dir) = folder();
    let (skill, pos) = cursor("---\nname: deploy\ndescription: d\n---\nSee [x](ref‸)\n");
    let items = completion(&skill, Some(&dir), pos);
    let l = labels(&items);
    assert!(
        l.contains(&"references/runbook.md") && l.contains(&"scripts/deploy.sh"),
        "{l:?}"
    );
    assert!(!l.contains(&"SKILL.md"));
    assert_eq!(edit_of(&items[0]).range.start, Position::new(4, 8));
    assert!(items[0]
        .detail
        .as_deref()
        .unwrap()
        .contains("not mentioned yet"));

    let (skill, pos) =
        cursor("---\nname: deploy\ndescription: d\n---\nRun `${CLAUDE_SKILL_DIR}/sc‸`\n");
    let items = completion(&skill, Some(&dir), pos);
    assert!(labels(&items).contains(&"scripts/run.py"));
    assert_eq!(edit_of(&items[0]).range.start, Position::new(4, 25));

    // No folder (unsaved): no files.
    assert!(completion(&skill, None, pos).is_empty());
}

#[test]
fn goes_to_linked_files() {
    let (_t, dir) = folder();
    let src = "---\nname: deploy\ndescription: d\n---\nSee [r](references/runbook.md) and [bad](nope.md).\nRun ${CLAUDE_SKILL_DIR}/scripts/deploy.sh or scripts/run.py.\n";
    let skill = skillsdbg_core::parse(src);
    let def = |line, col| definition(&skill, Some(&dir), Position::new(line, col));
    assert_eq!(def(4, 10), Some(dir.join("references/runbook.md")));
    assert_eq!(def(4, 5), Some(dir.join("references/runbook.md")));
    assert_eq!(def(4, 40), None);
    assert_eq!(def(5, 6), Some(dir.join("scripts/deploy.sh")));
    assert_eq!(def(5, 30), Some(dir.join("scripts/deploy.sh")));
    assert_eq!(def(5, 50), Some(dir.join("scripts/run.py")));
    assert_eq!(def(5, 1), None);
    assert_eq!(definition(&skill, None, Position::new(4, 10)), None);
}

#[test]
fn outline_nests_commands_and_links_under_headings() {
    let src = "---\nname: a\ndescription: d\n---\n# Top\n\nRun !`ls`\n\n## Sub\n\nSee [r](r.md)\n\n```md\n# not a heading\n```\n# Second\n";
    let symbols = symbols(&skillsdbg_core::parse(src));
    let names: Vec<&str> = symbols.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, vec!["frontmatter", "Top", "Second"]);
    let fm = symbols[0].children.as_ref().unwrap();
    assert_eq!(
        fm.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        vec!["name", "description"]
    );
    assert_eq!(fm[0].detail.as_deref(), Some("a"));
    let top = symbols[1].children.as_ref().unwrap();
    assert_eq!(
        top.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        vec!["!`ls`", "Sub"]
    );
    let sub = top[1].children.as_ref().unwrap();
    assert_eq!(sub[0].name, "r.md");
    assert_eq!(sub[0].kind, SymbolKind::FILE);
    // Every child lies within its parent.
    fn check_nesting(s: &DocumentSymbol) {
        for c in s.children.iter().flatten() {
            assert!(
                within(s.range, c.range.start) && within(s.range, c.range.end),
                "{} in {}",
                c.name,
                s.name
            );
            check_nesting(c);
        }
    }
    symbols.iter().for_each(check_nesting);
    assert_eq!(symbols[1].range.end.line, 14);
}

#[test]
fn quick_fixes_remove_their_finding() {
    let (_t, dir) = folder();
    let d = Some(dir.as_path());
    let cases: &[(&str, &str, &str)] = &[
        ("no-frontmatter", "Do the thing.\n", "---\nname: deploy\ndescription: What it does. Use when ...\n---\n\nDo the thing.\n"),
        ("missing-name", "---\ndescription: d\n---\nx\n", "---\nname: deploy\ndescription: d\n"),
        ("invalid-name", "---\nname: My Deploy!\ndescription: d\n---\nx\n", "name: my-deploy\n"),
        ("name-mismatch", "---\nname: other\ndescription: d\n---\nx\n", "name: deploy\n"),
        ("missing-description", "---\nname: deploy\n---\nx\n", "description: What it does. Use when the user asks to ...\n---"),
        ("broken-link", "---\nname: deploy\ndescription: d\n---\nSee [r](references/runbok.md#steps).\n", "(references/runbook.md#steps)"),
        ("missing-file", "---\nname: deploy\ndescription: d\n---\nRun ${CLAUDE_SKILL_DIR}/scripts/deplyo.sh\n", "${CLAUDE_SKILL_DIR}/scripts/deploy.sh"),
        ("unknown-field", "---\nname: deploy\ndescription: d\ntools: Read\n---\nx\n", "allowed-tools: Read\n"),
        ("unknown-tool", "---\nname: deploy\ndescription: d\nallowed-tools: Raed Grep\n---\nx\n", "allowed-tools: Read Grep\n"),
        ("unquoted-brackets", "---\nname: deploy\ndescription: d\nargument-hint: [env] [region]\n---\n$0 $1\n", "argument-hint: \"[env] [region]\"\n"),
        ("wrong-type", "---\nname: deploy\ndescription: d\nuser-invocable: \"false\"\n---\nx\n", "user-invocable: false\n"),
        ("dollar-number", "---\nname: deploy\ndescription: d\n---\nCosts $5 a month\n", "Costs \\$5 a month"),
        ("command-relative-path", "---\nname: deploy\ndescription: d\nallowed-tools: Bash(python3 *)\n---\nOut: !`python3 ./scripts/run.py || true`\n", "!`python3 ${CLAUDE_SKILL_DIR}/scripts/run.py || true`"),
        ("command-can-abort", "---\nname: deploy\ndescription: d\nallowed-tools: Bash\n---\n!`git log -1`\n", "!`git log -1 2>/dev/null || echo \"(unavailable)\"`"),
        ("fork-only-field", "---\nname: deploy\ndescription: d\nagent: Explore\n---\nx\n", "context: fork\n---"),
        // allowed-tools in every shape.
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\n---\n!`npm test`\n", "description: d\nallowed-tools: Bash(npm test *)\n---"),
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\nallowed-tools: Read\n---\n!`npm test`\n", "allowed-tools: Read Bash(npm test *)\n"),
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\nallowed-tools: Read, Grep\n---\n!`npm test`\n", "allowed-tools: Read, Grep, Bash(npm test *)\n"),
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\nallowed-tools: [Read]\n---\n!`npm test`\n", "allowed-tools: [Read, Bash(npm test *)]\n"),
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\nallowed-tools: \"Read\"\n---\n!`npm test`\n", "allowed-tools: \"Read Bash(npm test *)\"\n"),
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\nallowed-tools:\n  - Read\n---\n!`npm test`\n", "allowed-tools:\n  - Read\n  - Bash(npm test *)\n---"),
        ("command-not-preapproved", "---\nname: deploy\ndescription: d\nallowed-tools: Bash(git *)\n---\n!`git status; curl https://example.invalid`\n", "allowed-tools: Bash(git *) Bash(curl *)\n"),
    ];
    for (code, src, want) in cases {
        let out = fixed(src, d, code);
        assert!(out.contains(want), "{code}: {out:?} lacks {want:?}");
        let left = codes(&out, d);
        assert!(
            !left.contains(code),
            "{code} still reported after the fix:\n{out}\n{left:?}"
        );
        assert!(
            !left.contains(&"invalid-yaml"),
            "{code} broke the YAML:\n{out}"
        );
    }
}

#[test]
fn no_fix_for_shell_injection() {
    // Quoting doesn't stop `$(…)`, so there is nothing safe to offer.
    let src = "---\nname: deploy\ndescription: d\nallowed-tools: Bash\n---\n!`echo \"$0\"`\n";
    assert!(actions_for(src, None, "command-argument").is_empty());
}

#[test]
fn code_actions_for_the_requested_range() {
    let (_t, dir) = folder();
    let skill = skillsdbg_core::parse(DEPLOY);
    let findings = skillsdbg_core::check(&skill, Some(&dir));
    let uri = Url::from_file_path(dir.join("SKILL.md")).unwrap();
    let on = |line, col| {
        let p = Position::new(line, col);
        code_actions(&findings, Some(&dir), &uri, Range::new(p, p))
    };
    let link = on(14, 25);
    assert_eq!(link.len(), 1);
    assert_eq!(link[0].title, "Change link to `references/runbook.md`");
    assert_eq!(link[0].kind, Some(CodeActionKind::QUICKFIX));
    assert_eq!(link[0].is_preferred, Some(true));
    let diag = &link[0].diagnostics.as_ref().unwrap()[0];
    assert_eq!(
        diag.code,
        Some(NumberOrString::String("broken-link".into()))
    );
    let edits = &link[0].edit.as_ref().unwrap().changes.as_ref().unwrap()[&uri];
    assert_eq!(edits[0].new_text, "references/runbook.md#steps");

    let cmd = on(12, 12);
    let title = |t: &str| {
        cmd.iter()
            .find(|a| a.title == t)
            .unwrap_or_else(|| panic!("no {t}: {cmd:#?}"))
    };
    // Widening permissions is a decision, not a repair: never preferred.
    assert_eq!(
        title("Pre-approve with `Bash(gh pr *)`").is_preferred,
        Some(false)
    );
    // Falling back changes what the skill does: offered, not preferred.
    assert_eq!(
        title("Fall back instead of aborting").is_preferred,
        Some(false)
    );
    assert!(on(10, 2).is_empty());
}
