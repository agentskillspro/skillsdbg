# skillsdbg_lsp

[![crates.io](https://img.shields.io/crates/v/skillsdbg_lsp.svg?logo=rust)](https://crates.io/crates/skillsdbg_lsp)
[![docs.rs](https://img.shields.io/docsrs/skillsdbg_lsp?logo=docs.rs)](https://docs.rs/skillsdbg_lsp)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE)

> Language Server Protocol implementation for `.prompt.rtpl` files and Claude-style `SKILL.md` documents.

`skillsdbg_lsp` is the editor-integration layer of the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace — the IDE-grade debugger, language server, and static analyzer for LLM prompts. Built on [`tower-lsp`](https://crates.io/crates/tower-lsp), it powers structure-aware editing in VS Code, Neovim, Helix, Zed, and any other LSP-capable editor.

## What this crate provides

- **`run_server()`** — entry point. Starts a tower-lsp `LanguageServer` on stdio.

For **Agent Skills** (`SKILL.md`, or any Markdown file whose frontmatter has `name` and `description`), everything comes from [`skillsdbg-core`](https://crates.io/crates/skillsdbg-core), the same engine as the CLI:

- **Diagnostics** — every `skillsdbg check` finding, with its code, severity and exact range. The advice goes on its own `help:` line; a finding with a quick fix but no advice names the fix (`quick fix: …`). Open skills are re-checked when files in their folder change.
- **Quick fixes** — one code action per finding that has a typed fix in core (`Diagnostic::fix`): adding or correcting frontmatter fields, quoting `[env] [region]`, renaming unknown fields and tools, escaping `$5` in prose as `\$5`, fixing broken links (keeping the `#anchor`) and `${CLAUDE_SKILL_DIR}/…` paths, making command paths absolute, adding a fallback to a command, and pre-approving a command in `allowed-tools` (whatever shape the list has). Each is the only fix for its finding and is marked preferred, except the ones that change behaviour rather than repair it (adding a command fallback, adding `context: fork`). There is deliberately no fix for `command-argument`: quoting a placeholder doesn't stop shell injection.
- **Hover** — frontmatter field docs and the listing line the agent sees; what each placeholder becomes under Claude Code's rules (a missing `$1` stays as written, a missing named argument is empty, `\$1` is literal, `${CLAUDE_*}` expands inside inserted arguments, and when the arguments get appended as `ARGUMENTS: …`); for each !`command`, the permission check's verdict using the skill's `allowed-tools` plus the `Bash(…)` rules in `~/.claude/settings.json` and the project's `.claude/settings.json` / `.claude/settings.local.json` (found from the workspace folder holding the skill, else the skill's folder and its ancestors). A command that isn't allowed is flagged as one that would abort the skill outside auto mode; deny and ask rules abort in every mode.
- **Completion** — frontmatter keys and values, tool names (with the `Bash(…)` entries the skill's commands need first), placeholders, and file paths in the skill folder.
- **Go to definition** on links, `${CLAUDE_SKILL_DIR}/…` paths and relative paths.
- **Outline and semantic tokens** — frontmatter fields, headings, commands and links; escaped placeholders aren't highlighted as placeholders.

For **`.prompt.rtpl` templates** and plain prompts: annotation outline, template syntax checks (unmatched `{{ }}` / `{% %}`), semantic tokens and code lenses.

## Install

```toml
[dependencies]
skillsdbg_lsp = "0.1"
tokio = { version = "1", features = ["full"] }
```

## Example

Start the server as a subprocess of your editor — this is exactly what the bundled [`skillsdbg lsp`](https://crates.io/crates/skillsdbg) subcommand does:

```rust
use skillsdbg_lsp::run_server;

#[tokio::main]
async fn main() {
    run_server().await;
}
```

Then point your editor at it. For Neovim with `nvim-lspconfig`:

```lua
local lspconfig = require("lspconfig")
local configs = require("lspconfig.configs")

configs.skillsdbg = {
  default_config = {
    cmd = { "skillsdbg", "lsp" },
    filetypes = { "markdown", "prompt" },
    root_dir = lspconfig.util.root_pattern("skillsdbg.toml", ".git"),
  },
}

lspconfig.skillsdbg.setup({})
```

## What an editor sees

Once `did_open` arrives, the server:

1. Decides whether the document is a skill (by name or frontmatter) or a template.
2. For a skill: parses it and runs every check with `skillsdbg-core`, keeping the findings (and their fixes) for code actions. For a template: builds a `PromptIR` from its annotations.
3. Publishes diagnostics, and for a skill on disk asks the client to watch its folder, so adding or removing a linked file re-checks it.

Hover reads the permission settings fresh each time, so edits to `.claude/settings.json` show up without reopening the skill. The request/response surface is the standard LSP; no custom methods are needed.

## See also

- **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** — the full workspace and CLI.
- [`skillsdbg_ir`](https://crates.io/crates/skillsdbg_ir) — `PromptIR` and `IRNode` types.
- [`skillsdbg_template`](https://crates.io/crates/skillsdbg_template) — annotation parser used in the fast path.
- [`skillsdbg-core`](https://crates.io/crates/skillsdbg-core) — the skill model, checks and fixes behind the SKILL.md features.
- [VS Code extension features](https://skillsdbg.agentskillspro.com/vscode/features/) — what the LSP enables in the UI.

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
