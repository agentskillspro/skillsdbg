//! The server end to end: JSON-RPC over an in-memory pipe, against a skill
//! folder on disk.

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tower_lsp::lsp_types::Url;
use tower_lsp::{LspService, Server};

use crate::SkillsdbgServer;

struct Client {
    writer: DuplexStream,
    reader: BufReader<DuplexStream>,
    next_id: i64,
}

impl Client {
    fn start() -> Self {
        let (client_write, server_read) = tokio::io::duplex(1 << 20);
        let (server_write, client_read) = tokio::io::duplex(1 << 20);
        let (service, socket) = LspService::new(SkillsdbgServer::new);
        tokio::spawn(Server::new(server_read, server_write, socket).serve(service));
        Self {
            writer: client_write,
            reader: BufReader::new(client_read),
            next_id: 0,
        }
    }

    async fn send(&mut self, msg: Value) {
        let body = msg.to_string();
        let frame = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        self.writer.write_all(frame.as_bytes()).await.unwrap();
    }

    async fn recv(&mut self) -> Value {
        let mut len = 0;
        loop {
            let mut line = String::new();
            self.reader.read_line(&mut line).await.unwrap();
            let line = line.trim();
            if line.is_empty() {
                break;
            }
            if let Some(n) = line.strip_prefix("Content-Length: ") {
                len = n.parse().unwrap();
            }
        }
        let mut body = vec![0; len];
        self.reader.read_exact(&mut body).await.unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    async fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc": "2.0", "method": method, "params": params}))
            .await;
    }

    async fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        let mut msg = json!({"jsonrpc": "2.0", "id": id, "method": method});
        if !params.is_null() {
            msg["params"] = params;
        }
        self.send(msg).await;
        loop {
            let msg = self.recv().await;
            if msg["id"] == id && msg.get("method").is_none() {
                assert!(msg.get("error").is_none(), "{msg}");
                return msg["result"].clone();
            }
        }
    }

    async fn diagnostics_for(&mut self, uri: &str) -> Vec<Value> {
        loop {
            let msg = self.recv().await;
            if msg["method"] == "textDocument/publishDiagnostics" && msg["params"]["uri"] == uri {
                return msg["params"]["diagnostics"].as_array().unwrap().clone();
            }
        }
    }
}

#[tokio::test]
async fn serves_a_skill_end_to_end() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("deploy");
    std::fs::create_dir_all(dir.join("references")).unwrap();
    std::fs::write(dir.join("references/runbook.md"), "# Runbook\n").unwrap();
    let text = "---\nname: deploy\ndescription: Deploy the app. Use when asked to deploy.\n---\n\n# Deploy\n\nRead [the runbook](references/runbok.md).\n\nTests: !`npm test`\n";
    // The project's settings allow the command.
    std::fs::create_dir_all(t.path().join(".git")).unwrap();
    std::fs::create_dir_all(t.path().join(".claude")).unwrap();
    std::fs::write(
        t.path().join(".claude/settings.json"),
        r#"{"permissions":{"allow":["Bash(npm test *)"]}}"#,
    )
    .unwrap();
    let root = Url::from_directory_path(t.path()).unwrap().to_string();
    std::fs::write(dir.join("SKILL.md"), text).unwrap();
    let uri = Url::from_file_path(dir.join("SKILL.md"))
        .unwrap()
        .to_string();

    let mut c = Client::start();
    let init = c
        .request(
            "initialize",
            json!({"capabilities": {}, "processId": null, "rootUri": root}),
        )
        .await;
    let caps = &init["capabilities"];
    assert_eq!(caps["hoverProvider"], true);
    assert_eq!(caps["definitionProvider"], true);
    assert!(caps["completionProvider"]["triggerCharacters"]
        .as_array()
        .unwrap()
        .contains(&json!("$")));
    c.notify("initialized", json!({})).await;

    c.notify(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "languageId": "markdown", "version": 1, "text": text}}),
    )
    .await;
    let diags = c.diagnostics_for(&uri).await;
    let broken = diags
        .iter()
        .find(|d| d["code"] == "broken-link")
        .unwrap_or_else(|| panic!("{diags:#?}"));
    assert_eq!(
        broken["range"]["start"],
        json!({"line": 7, "character": 19})
    );
    assert_eq!(broken["severity"], 1);
    assert_eq!(broken["source"], "skillsdbg");

    let at = |line: u32, character: u32| json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": character}});
    let hover = c.request("textDocument/hover", at(2, 2)).await;
    let value = hover["contents"]["value"].as_str().unwrap();
    assert!(value.contains("- deploy: Deploy the app."), "{value}");

    let def = c.request("textDocument/definition", at(7, 5)).await;
    assert_eq!(def, Value::Null, "the link is broken");

    let hover = c.request("textDocument/hover", at(9, 12)).await;
    let value = hover["contents"]["value"].as_str().unwrap();
    assert!(value.contains("Permission check: **allowed**"), "{value}");
    assert!(value.contains(".claude/settings.json"), "{value}");

    let mut actions_params = at(7, 25);
    actions_params["range"] =
        json!({"start": {"line": 7, "character": 25}, "end": {"line": 7, "character": 25}});
    actions_params["context"] = json!({"diagnostics": []});
    let actions = c.request("textDocument/codeAction", actions_params).await;
    assert_eq!(
        actions[0]["title"],
        "Change link to `references/runbook.md`"
    );

    let lenses = c
        .request(
            "textDocument/codeLens",
            json!({"textDocument": {"uri": uri}}),
        )
        .await;
    assert_eq!(lenses, Value::Null);

    let symbols = c
        .request(
            "textDocument/documentSymbol",
            json!({"textDocument": {"uri": uri}}),
        )
        .await;
    assert_eq!(symbols[1]["name"], "Deploy");

    // Fixing the link in the editor clears the error and enables go to definition.
    let fixed = text.replace("runbok", "runbook");
    c.notify(
        "textDocument/didChange",
        json!({"textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text": fixed}]}),
    )
    .await;
    let diags = c.diagnostics_for(&uri).await;
    assert!(
        diags.iter().all(|d| d["code"] != "broken-link"),
        "{diags:#?}"
    );
    let def = c.request("textDocument/definition", at(7, 25)).await;
    assert!(def["uri"]
        .as_str()
        .unwrap()
        .ends_with("/deploy/references/runbook.md"));

    let completion = c.request("textDocument/completion", at(3, 0)).await;
    assert_eq!(completion, Value::Null, "no completion on the closing ---");

    // A file appearing in the folder re-checks the open skill.
    let broken_again = fixed.replace("runbook.md)", "guide.md)");
    c.notify(
        "textDocument/didChange",
        json!({"textDocument": {"uri": uri, "version": 3}, "contentChanges": [{"text": broken_again}]}),
    )
    .await;
    let diags = c.diagnostics_for(&uri).await;
    assert!(diags.iter().any(|d| d["code"] == "broken-link"));
    std::fs::write(dir.join("references/guide.md"), "# Guide\n").unwrap();
    let guide = Url::from_file_path(dir.join("references/guide.md")).unwrap();
    c.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": [{"uri": guide, "type": 1}]}),
    )
    .await;
    let diags = c.diagnostics_for(&uri).await;
    assert!(
        diags.iter().all(|d| d["code"] != "broken-link"),
        "{diags:#?}"
    );

    c.request("shutdown", Value::Null).await;
}

#[tokio::test]
async fn templates_keep_their_features() {
    let mut c = Client::start();
    c.request("initialize", json!({"capabilities": {}})).await;
    c.notify("initialized", json!({})).await;
    let uri = "file:///tmp/greet.prompt.rtpl";
    let text = "// @rule RULE:GREET\nHello {{ name }\n";
    c.notify(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "languageId": "rtpl", "version": 1, "text": text}}),
    )
    .await;
    let diags = c.diagnostics_for(uri).await;
    assert!(
        diags.iter().any(|d| d["message"] == "Unclosed {{"),
        "{diags:#?}"
    );
    let lenses = c
        .request(
            "textDocument/codeLens",
            json!({"textDocument": {"uri": uri}}),
        )
        .await;
    assert_eq!(lenses[0]["command"]["command"], "skillsdbg.debug");
    let hover = c
        .request(
            "textDocument/hover",
            json!({"textDocument": {"uri": uri}, "position": {"line": 0, "character": 3}}),
        )
        .await;
    assert_eq!(hover, Value::Null);
}
