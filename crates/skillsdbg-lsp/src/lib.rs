//! The skillsdbg language server.
//!
//! For Agent Skills (`SKILL.md`), built on `skillsdbg-core`:
//! - diagnostics from `skillsdbg_core::check`, with the fix on its own line,
//!   re-checked when files in the skill folder change
//! - hover: frontmatter field docs and the listing line the agent sees,
//!   what each `$…` placeholder becomes (Claude Code's substitution rules),
//!   what a !`command` does and the permission check's verdict on it (with
//!   the Bash rules from your `.claude/settings*.json`), and where each
//!   link points
//! - completion: frontmatter keys and values, tool names, placeholders and
//!   file paths in the skill folder
//! - go to definition on links and `${CLAUDE_SKILL_DIR}/…` paths
//! - outline, semantic tokens, and quick fixes: the typed fixes
//!   `skillsdbg_core::check` attaches to its findings
//!
//! For `.prompt.rtpl` templates and plain prompts: annotation outline,
//! template syntax checks, semantic tokens and code lenses.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use skillsdbg_core::permission::Rules;
use skillsdbg_core::{Diagnostic as Finding, Skill};
use skillsdbg_ir::PromptIR;
use tokio::sync::{Mutex, RwLock};
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};

mod semantic_tokens;
pub mod skill;
mod template;
mod text;

pub use semantic_tokens::LEGEND;

/// What the server knows about an open document.
enum Analysis {
    Skill {
        skill: Box<Skill>,
        /// The skill folder; `None` for unsaved buffers.
        dir: Option<PathBuf>,
        findings: Vec<Finding>,
    },
    Prompt {
        ir: PromptIR,
    },
}

struct Document {
    text: String,
    version: Option<i32>,
    analysis: Analysis,
}

/// Analyze a document and return its diagnostics.
fn analyze(uri: &Url, text: &str, version: Option<i32>) -> (Analysis, Vec<Diagnostic>) {
    if skill::is_skill_document(uri, text) {
        let parsed = skillsdbg_core::parse(text);
        let dir = skill::skill_dir(uri);
        let findings = skillsdbg_core::check(&parsed, dir.as_deref());
        let diagnostics = findings
            .iter()
            .map(|d| skill::to_lsp(d, dir.as_deref()))
            .collect();
        let analysis = Analysis::Skill {
            skill: Box::new(parsed),
            dir,
            findings,
        };
        (analysis, diagnostics)
    } else {
        let ir = template::generate_ir(uri, text, version.unwrap_or(0));
        let diagnostics = template::validate(text)
            .iter()
            .map(template::to_lsp)
            .collect();
        (Analysis::Prompt { ir }, diagnostics)
    }
}

/// The skillsdbg language server.
pub struct SkillsdbgServer {
    client: Client,
    documents: Arc<RwLock<HashMap<Url, Document>>>,
    /// The client can watch a folder for us (dynamic registration with
    /// relative patterns).
    can_watch: AtomicBool,
    watched: Mutex<HashSet<PathBuf>>,
    /// Workspace folders, for finding the project's permission settings.
    roots: RwLock<Vec<PathBuf>>,
}

impl SkillsdbgServer {
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
            can_watch: AtomicBool::new(false),
            watched: Mutex::new(HashSet::new()),
            roots: RwLock::new(Vec::new()),
        }
    }

    /// The permission rules that apply to a skill in `dir`: from the
    /// workspace folder holding it (else the folder and its ancestors, up to
    /// the repository root) and from `~/.claude/settings.json`.
    async fn rules(&self, dir: Option<&Path>) -> Rules {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from);
        let roots = self.roots.read().await;
        let project = match dir {
            Some(d) => roots
                .iter()
                .filter(|r| d.starts_with(r))
                .max_by_key(|r| r.components().count())
                .map_or(d, PathBuf::as_path),
            // An unsaved buffer: the first workspace folder, else just home.
            None => match roots.first().or(home.as_ref()) {
                Some(r) => r.as_path(),
                None => return Rules::default(),
            },
        };
        Rules::load(project, home.as_deref())
    }

    /// Re-analyze a document and publish its diagnostics.
    async fn update(&self, uri: Url, text: String, version: Option<i32>) {
        let (analysis, diagnostics) = analyze(&uri, &text, version);
        let watch = match &analysis {
            Analysis::Skill { dir: Some(dir), .. } => Some(dir.clone()),
            _ => None,
        };
        self.documents.write().await.insert(
            uri.clone(),
            Document {
                text,
                version,
                analysis,
            },
        );
        self.client
            .publish_diagnostics(uri, diagnostics, version)
            .await;
        if let Some(dir) = watch {
            self.watch(dir).await;
        }
    }

    /// Re-check open skills whose folder contains `changed` (a file that was
    /// created, deleted or saved), since links and orphans depend on it.
    async fn recheck_around(&self, changed: &Path) {
        let stale: Vec<(Url, String, Option<i32>)> = {
            let docs = self.documents.read().await;
            docs.iter()
                .filter(|(uri, doc)| match &doc.analysis {
                    Analysis::Skill { dir: Some(dir), .. } => {
                        changed.starts_with(dir)
                            && uri.to_file_path().ok().as_deref() != Some(changed)
                    }
                    _ => false,
                })
                .map(|(uri, doc)| (uri.clone(), doc.text.clone(), doc.version))
                .collect()
        };
        for (uri, text, version) in stale {
            self.update(uri, text, version).await;
        }
    }

    /// Ask the client to tell us about file changes in a skill folder.
    async fn watch(&self, dir: PathBuf) {
        if !self.can_watch.load(Ordering::Relaxed) || !self.watched.lock().await.insert(dir.clone())
        {
            return;
        }
        let Ok(base) = Url::from_directory_path(&dir) else {
            return;
        };
        let options = DidChangeWatchedFilesRegistrationOptions {
            watchers: vec![FileSystemWatcher {
                glob_pattern: GlobPattern::Relative(RelativePattern {
                    base_uri: OneOf::Right(base),
                    pattern: "**/*".into(),
                }),
                kind: None,
            }],
        };
        let registration = Registration {
            id: format!("skillsdbg-watch:{}", dir.display()),
            method: "workspace/didChangeWatchedFiles".into(),
            register_options: serde_json::to_value(options).ok(),
        };
        // Don't hold up the notification that triggered this.
        let client = self.client.clone();
        tokio::spawn(async move {
            let _ = client.register_capability(vec![registration]).await;
        });
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for SkillsdbgServer {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        #[allow(deprecated)]
        let roots: Vec<PathBuf> = match &params.workspace_folders {
            Some(folders) => folders
                .iter()
                .filter_map(|f| f.uri.to_file_path().ok())
                .collect(),
            None => params
                .root_uri
                .iter()
                .filter_map(|u| u.to_file_path().ok())
                .collect(),
        };
        *self.roots.write().await = roots;
        let watch = params
            .capabilities
            .workspace
            .and_then(|w| w.did_change_watched_files)
            .is_some_and(|w| {
                w.dynamic_registration == Some(true) && w.relative_pattern_support == Some(true)
            });
        self.can_watch.store(watch, Ordering::Relaxed);
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Options(
                    TextDocumentSyncOptions {
                        open_close: Some(true),
                        change: Some(TextDocumentSyncKind::FULL),
                        save: Some(TextDocumentSyncSaveOptions::SaveOptions(SaveOptions {
                            include_text: Some(false),
                        })),
                        ..Default::default()
                    },
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(
                        ["$", "{", "/", "(", ":", " ", "-"]
                            .iter()
                            .map(|s| s.to_string())
                            .collect(),
                    ),
                    resolve_provider: Some(false),
                    ..Default::default()
                }),
                definition_provider: Some(OneOf::Left(true)),
                code_action_provider: Some(CodeActionProviderCapability::Options(
                    CodeActionOptions {
                        code_action_kinds: Some(vec![CodeActionKind::QUICKFIX]),
                        resolve_provider: Some(false),
                        ..Default::default()
                    },
                )),
                document_symbol_provider: Some(OneOf::Left(true)),
                semantic_tokens_provider: Some(
                    SemanticTokensServerCapabilities::SemanticTokensOptions(
                        SemanticTokensOptions {
                            legend: LEGEND.clone(),
                            full: Some(SemanticTokensFullOptions::Bool(true)),
                            range: Some(false),
                            ..Default::default()
                        },
                    ),
                ),
                code_lens_provider: Some(CodeLensOptions {
                    resolve_provider: Some(false),
                }),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "skillsdbg".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "skillsdbg language server ready")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let doc = params.text_document;
        self.update(doc.uri, doc.text, Some(doc.version)).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let doc = params.text_document;
        if let Some(change) = params.content_changes.into_iter().last() {
            self.update(doc.uri, change.text, Some(doc.version)).await;
        }
    }

    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        let uri = params.text_document.uri;
        let current = {
            let docs = self.documents.read().await;
            docs.get(&uri).map(|d| (d.text.clone(), d.version))
        };
        if let Some((text, version)) = params.text.map(|t| (t, None)).or(current) {
            self.update(uri.clone(), text, version).await;
        }
        if let Ok(path) = uri.to_file_path() {
            self.recheck_around(&path).await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        self.documents.write().await.remove(&uri);
        self.client.publish_diagnostics(uri, Vec::new(), None).await;
    }

    async fn did_change_watched_files(&self, params: DidChangeWatchedFilesParams) {
        let paths: HashSet<PathBuf> = params
            .changes
            .iter()
            .filter_map(|c| c.uri.to_file_path().ok())
            .collect();
        for path in paths {
            self.recheck_around(&path).await;
        }
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let p = params.text_document_position_params;
        let docs = self.documents.read().await;
        Ok(match docs.get(&p.text_document.uri).map(|d| &d.analysis) {
            Some(Analysis::Skill { skill, dir, .. }) => {
                // Read fresh each time: settings change outside the editor.
                let rules = self.rules(dir.as_deref()).await;
                skill::hover(skill, dir.as_deref(), &rules, p.position)
            }
            _ => None,
        })
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let p = params.text_document_position;
        let docs = self.documents.read().await;
        let items = match docs.get(&p.text_document.uri).map(|d| &d.analysis) {
            Some(Analysis::Skill { skill, dir, .. }) => {
                skill::completion(skill, dir.as_deref(), p.position)
            }
            _ => Vec::new(),
        };
        Ok((!items.is_empty()).then_some(CompletionResponse::Array(items)))
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let p = params.text_document_position_params;
        let docs = self.documents.read().await;
        let target = match docs.get(&p.text_document.uri).map(|d| &d.analysis) {
            Some(Analysis::Skill { skill, dir, .. }) => {
                skill::definition(skill, dir.as_deref(), p.position)
            }
            _ => None,
        };
        Ok(target
            .and_then(|path| Url::from_file_path(path).ok())
            .map(|uri| GotoDefinitionResponse::Scalar(Location::new(uri, Range::default()))))
    }

    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        if let Some(only) = &params.context.only {
            if !only
                .iter()
                .any(|k| CodeActionKind::QUICKFIX.as_str().starts_with(k.as_str()))
            {
                return Ok(None);
            }
        }
        let uri = params.text_document.uri;
        let docs = self.documents.read().await;
        let actions = match docs.get(&uri).map(|d| &d.analysis) {
            Some(Analysis::Skill { dir, findings, .. }) => {
                skill::code_actions(findings, dir.as_deref(), &uri, params.range)
            }
            _ => Vec::new(),
        };
        Ok((!actions.is_empty()).then(|| {
            actions
                .into_iter()
                .map(CodeActionOrCommand::CodeAction)
                .collect()
        }))
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> Result<Option<DocumentSymbolResponse>> {
        let docs = self.documents.read().await;
        Ok(docs
            .get(&params.text_document.uri)
            .map(|d| match &d.analysis {
                Analysis::Skill { skill, .. } => skill::symbols(skill),
                Analysis::Prompt { ir } => template::symbols(ir),
            })
            .map(DocumentSymbolResponse::Nested))
    }

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> Result<Option<SemanticTokensResult>> {
        let docs = self.documents.read().await;
        Ok(docs.get(&params.text_document.uri).map(|d| {
            let data = match &d.analysis {
                Analysis::Skill { skill, .. } => semantic_tokens::tokenize_skill(skill),
                Analysis::Prompt { .. } => semantic_tokens::tokenize(&d.text),
            };
            SemanticTokensResult::Tokens(SemanticTokens {
                result_id: None,
                data,
            })
        }))
    }

    async fn code_lens(&self, params: CodeLensParams) -> Result<Option<Vec<CodeLens>>> {
        let docs = self.documents.read().await;
        // SKILL.md gets none: the editor extension draws its own
        // (Show / Step / Debug / Share).
        Ok(
            match docs.get(&params.text_document.uri).map(|d| &d.analysis) {
                Some(Analysis::Prompt { ir }) => {
                    Some(template::code_lenses(&params.text_document.uri, ir))
                }
                _ => None,
            },
        )
    }
}

/// Run the language server on stdin/stdout.
pub async fn run_server() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(SkillsdbgServer::new);
    Server::new(stdin, stdout, socket).serve(service).await;
}

#[cfg(test)]
mod e2e;
