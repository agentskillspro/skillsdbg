# prompt_lsp

[![crates.io](https://img.shields.io/crates/v/prompt_lsp.svg?logo=rust)](https://crates.io/crates/prompt_lsp)
[![docs.rs](https://img.shields.io/docsrs/prompt_lsp?logo=docs.rs)](https://docs.rs/prompt_lsp)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/skelf-research/lmdbg/blob/main/LICENSE)

> Language Server Protocol implementation for `.prompt.rtpl` files and Claude-style `SKILL.md` documents.

`prompt_lsp` is the editor-integration layer of the **[PromptDbg](https://github.com/skelf-research/lmdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. Built on [`tower-lsp`](https://crates.io/crates/tower-lsp), it powers structure-aware editing in VS Code, Neovim, Helix, Zed, and any other LSP-capable editor.

## What this crate provides

- **`run_server()`** — entry point. Starts a tower-lsp `LanguageServer` on stdio.
- **Document state cache** — keyed by URI, tracks content, document kind (`Template` / `Skill` / `PlainPrompt`), and last-known IR.
- **Document symbols** — IR nodes mapped to LSP `DocumentSymbol`s: `Rule → Method`, `Condition → Event`, `Breakpoint → Boolean`, `Section → Namespace`, `Directive → Property`, `SkillInstruction → Function`, `SkillConstraint → Constant`.
- **Semantic tokens** — context-aware syntax classification for `{{ … }}` interpolation, `{% … %}` control flow, `// @rule` / `// @condition` / `// @breakpoint` annotations, and skill substitutions.
- **Code lenses** — *Debug prompt*, *Run tests*, *Toggle breakpoint* inline actions above rules.
- **Diagnostics** — published on `did_open` and `did_change`. Combines lint output from [`prompt_slm`](https://crates.io/crates/prompt_slm) with local template-syntax validation (unmatched `{{ }}` / `{% %}` blocks).
- **`SKILL.md` support** — detects skill files by filename + content patterns and surfaces frontmatter, substitutions, and command-execution sites as IR nodes.

## Install

```toml
[dependencies]
prompt_lsp = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Example

Start the server as a subprocess of your editor — this is exactly what the bundled [`promptdbg lsp`](https://crates.io/crates/promptdbg) subcommand does:

```rust
use prompt_lsp::run_server;

#[tokio::main]
async fn main() {
    run_server().await;
}
```

Then point your editor at it. For Neovim with `nvim-lspconfig`:

```lua
local lspconfig = require("lspconfig")
local configs = require("lspconfig.configs")

configs.promptdbg = {
  default_config = {
    cmd = { "promptdbg", "lsp" },
    filetypes = { "prompt" },
    root_dir = lspconfig.util.root_pattern("promptdbg.toml", ".git"),
  },
}

lspconfig.promptdbg.setup({})
```

## What an editor sees

Once `did_open` arrives, the server:

1. Detects the document kind from the filename (`.prompt.rtpl`, `SKILL.md`, anything else).
2. Builds a `PromptIR` — locally from annotations for fast feedback, or via `prompt_slm` for full semantic analysis.
3. Publishes diagnostics (template parse errors + lint findings).
4. Caches the IR keyed by URI so subsequent `documentSymbol` / `semanticTokens` / `codeLens` requests are instant.

The exact request/response surface is the standard LSP — no custom methods required for the core experience. Custom `prompt/*` methods are reserved for the VS Code extension's deeper integrations (see [`editors/vscode`](https://github.com/skelf-research/lmdbg/tree/main/editors/vscode)).

## See also

- **[PromptDbg](https://github.com/skelf-research/lmdbg)** — the full workspace and CLI.
- [`prompt_ir`](https://crates.io/crates/prompt_ir) — `PromptIR` and `IRNode` types.
- [`prompt_template`](https://crates.io/crates/prompt_template) — annotation parser used in the fast path.
- [`prompt_slm`](https://crates.io/crates/prompt_slm) — full SLM-backed analyzer.
- [VS Code extension features](https://promptdbg.dev/vscode/features/) — what the LSP enables in the UI.

## License

[MIT](https://github.com/skelf-research/lmdbg/blob/main/LICENSE) © PromptDbg Contributors.
