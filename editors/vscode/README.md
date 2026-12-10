# skillsdbg for VS Code

**See exactly what your agent receives when an Agent Skill runs.**

You write a `SKILL.md`. Claude Code doesn't send that file. It sends a
rendered version: arguments filled in, `` !`commands` `` replaced by their
output. When a skill misbehaves, that rendered text is
what you need to see. skillsdbg shows it to you next to the file you're
editing, with its token cost, and updates it every time you save.

<!-- TODO: add images/preview.png: SKILL.md on the left, "what the agent receives" preview on the right, token count in the status bar -->

## What you get

### What the agent receives, beside your skill

Open any `SKILL.md` and click the eye icon in the editor title bar, or the
**Show what the agent receives** lens at the top of the file. Type the
arguments you'd use after `/your-skill`. The preview opens beside your skill:

- `$ARGUMENTS`, `$ARGUMENTS[N]`, `$N` and `${CLAUDE_SESSION_ID}` are filled in
  exactly as the agent would fill them.
- The status bar shows how many tokens it costs and how many issues skillsdbg
  found. Click it to open the Problems panel.
- Save the skill, or any file in its folder, and the preview re-renders.

`` !`commands` `` are shown, not run. To see their real output, use
**skillsdbg: Show what the agent receives (run !commands)**. It asks before
running anything, because the commands run on your machine, as you.

<!-- TODO: add images/exec-confirm.png: the confirmation before --exec -->

### Step through a skill

**skillsdbg: Step through skill** opens a terminal that walks you through
rendering one step at a time: the one line the agent sees before choosing
the skill, the arguments, each placeholder, each command, and the final text. Or press F5 on a `SKILL.md` to do the same in the VS Code
debugger, with breakpoints in the gutter.

<!-- TODO: add images/step.gif: stepping through a skill in the debugger -->

### Find what's broken in every skill

**skillsdbg: Check all skills** runs `skillsdbg check` on your workspace:
every skill Claude Code would load, what each costs, and what's wrong with it.
While you edit, the same problems show up as squiggles in the file, and the
frontmatter, Markdown, substitutions and `` !`commands` `` are highlighted so
you can see at a glance what will change before the agent reads it.

<!-- TODO: add images/check.png: check output in the terminal -->

### Share it

**skillsdbg: Share what the agent receives** uploads one run and gives you a
link for a bug report or a PR review (free AgentSkillsPro account; it shows
what will be uploaded and masks anything that looks like a secret first).

### Prompt templates

`.prompt.rtpl` templates are still supported: highlighting, diagnostics,
breakpoints, and commands that run `skillsdbg prompt <run|debug|analyze|render|test|breakpoints|fix>`
on the current file.

## Install

The extension drives the `skillsdbg` command-line tool. If it can't find it,
it tells you and copies an install command for you. Any of these work:

```sh
npm install -g @agentskillspro/skillsdbg    # or try it once: npx @agentskillspro/skillsdbg
curl -fsSL https://github.com/agentskillspro/skillsdbg/releases/latest/download/install.sh | sh
cargo install skillsdbg
```

The extension looks for `skillsdbg` in the `skillsdbg.path` setting, then on
your `PATH`, then in `~/.local/bin` and `~/.cargo/bin`.

## Commands

| Command | What it does |
| --- | --- |
| skillsdbg: Show what the agent receives | Rendered skill beside the editor, refreshed on save |
| skillsdbg: Show what the agent receives (run !commands) | Same, with the skill's commands actually run (asks first) |
| skillsdbg: Step through skill | `skillsdbg step` in a terminal |
| skillsdbg: Debug skill | Step through the skill in the VS Code debugger |
| skillsdbg: Check all skills | `skillsdbg check` on the workspace |
| skillsdbg: Share what the agent receives | `skillsdbg share` in a terminal |
| skillsdbg: Debug prompt template | Debug a `.prompt.rtpl` in the VS Code debugger |
| skillsdbg: Prompt: Run / Debug in terminal / Analyze / Render / Generate tests / Suggest breakpoints / Suggest fixes | `skillsdbg prompt …` on the current template |
| skillsdbg: Install the skillsdbg CLI | Install instructions, if it isn't found |
| skillsdbg: Restart language server | Restart `skillsdbg lsp` |

Every skill command also works from the explorer's right-click menu on a
`SKILL.md`. Without one open, it asks which skill you mean.

## Debugging from launch.json

```jsonc
{
  "type": "skillsdbg",
  "request": "launch",
  "name": "Step through /deploy",
  "skill": "${workspaceFolder}/.claude/skills/deploy/SKILL.md",
  "args": "staging --dry-run",   // what you'd type after /deploy
  "exec": false                  // true runs the skill's !`commands` (asks first)
}
```

For prompt templates use `"program"` (plus `"context"`, `"contextFile"`,
`"templateOnly"`) instead of `"skill"`.

You can also run skillsdbg from `tasks.json`:

```jsonc
{ "type": "skillsdbg", "command": "check", "label": "Check skills" }
```

## Settings

| Setting | Default | |
| --- | --- | --- |
| `skillsdbg.path` | `""` | Path to the `skillsdbg` binary |
| `skillsdbg.preview.refreshOnSave` | `true` | Re-render open previews when you save |
| `skillsdbg.codeLens.enabled` | `true` | Show the lenses at the top of each `SKILL.md` |
| `skillsdbg.trace.server` | `"off"` | Log language server traffic |

`SKILL.md` files open in the **Agent Skill** language mode. If you'd rather
keep the plain Markdown mode (for Markdown preview, say), switch the language
mode to Markdown; diagnostics and every skillsdbg command keep working.

## Links

- Docs: <https://skillsdbg.agentskillspro.com>
- Source and issues: <https://github.com/agentskillspro/skillsdbg>
- Part of AgentSkillsPro, next to [pruf](https://pruf.agentskillspro.com)
  ("does my skill fire?")

MIT licensed.
