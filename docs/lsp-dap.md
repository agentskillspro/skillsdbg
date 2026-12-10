# Editor support

`skillsdbg lsp` is a language server and `skillsdbg dap` a debug adapter,
both over stdio. The VS Code extension (`editors/vscode`) starts them for you.
Any other editor can use them directly.

## Language server

It treats a file as a skill if it is named `SKILL.md` (any case), or if its
frontmatter has both `name` and `description`. `.prompt.rtpl` templates keep
their own features.

| Feature | What you get |
|---|---|
| Diagnostics | Every `skillsdbg check` finding, as you type. Findings about another file link to it. The skill is re-checked when files in its folder change. |
| Hover | Field docs; the listing line and its tokens on `name`/`description`; what a placeholder becomes; whether a command is pre-approved; a linked file's size, or the nearest match if it's missing. |
| Completion | Frontmatter fields and values, tool names (including the exact `Bash(…)` entries your commands need), `$ARGUMENTS`/`$0`/named arguments/`${CLAUDE_…}`, and file paths after `](` or `${CLAUDE_SKILL_DIR}/`. |
| Go to definition | Link targets, `${CLAUDE_SKILL_DIR}/…` and relative paths. |
| Quick fixes | Names, broken links, unknown fields and tools, unquoted values, relative script paths, unquoted arguments in commands, `\|\| true` fallbacks, `context: fork`, and pre-approving a command in `allowed-tools`. |
| Outline | Frontmatter fields, headings, commands and links. |
| Semantic tokens | Placeholders, commands and link targets. |

### Neovim (0.11+)

```lua
vim.lsp.config('skillsdbg', {
  cmd = { 'skillsdbg', 'lsp' },
  filetypes = { 'markdown' },
  root_markers = { '.claude', '.git' },
})
vim.lsp.enable('skillsdbg')
```

### Helix (`languages.toml`)

```toml
[language-server.skillsdbg]
command = "skillsdbg"
args = ["lsp"]

[[language]]
name = "markdown"
language-servers = ["marksman", "skillsdbg"]
```

## Debug adapter

Launch configuration (`type: skillsdbg` in VS Code):

| Field | Meaning |
|---|---|
| `skill` | SKILL.md or its folder |
| `args` | The arguments as typed after `/name` |
| `exec` | Run the `` !`commands` `` for real (default: false) |
| `autoMode` | Simulate auto mode: commands no rule allows don't abort |
| `cwd` | The project folder commands run in (default: the workspace) |
| `stopOnEntry` | Stop at the first phase |
| `timeout` | Seconds per command (default 120, as in Claude Code) |

The phases are frames: the listing line, the arguments, each placeholder,
each command, and the output. Set breakpoints on the line of a placeholder
or a command. Stepping moves phase by phase. At each stop you can inspect:

- Arguments, Variables and the Command about to run (after substitution,
  and whether it is pre-approved);
- the results of earlier commands, the listing, the findings, and the output
  so far.

The Debug Console streams every phase and ends with the text the model
reads. If the skill aborts, it ends with the reason. You can evaluate `$0`,
`${CLAUDE_SKILL_DIR}`, `output` and similar expressions there.
