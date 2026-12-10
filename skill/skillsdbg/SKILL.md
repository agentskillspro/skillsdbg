---
name: skillsdbg
description: See exactly what an Agent Skill (SKILL.md) sends to the model, and find what breaks it at runtime - broken links, failing !`commands`, empty $0/$ARGUMENTS placeholders, wrong frontmatter, context cost. Use when the user asks to debug, test, preview, check or fix a skill, asks why a skill behaves oddly or aborts, or is writing a new skill.
argument-hint: "[skill name or path] [arguments]"
allowed-tools: Bash(skillsdbg) Bash(skillsdbg --json) Bash(skillsdbg check) Bash(skillsdbg check --format json) Bash(npx -y @agentskillspro/skillsdbg) Bash(npx -y @agentskillspro/skillsdbg check) Read
---

# skillsdbg

skillsdbg is a CLI that renders a skill the way the agent does and checks it.
Run it with Bash. If `skillsdbg` isn't installed, use
`npx -y @agentskillspro/skillsdbg` in its place (it downloads on first use).
Checking and previewing need no account and no network.

This skill pre-approves only the read-only overview and check (`skillsdbg`,
`skillsdbg check`, and their JSON forms); anything that writes files or runs
a skill's commands asks the user first, as it should. Run each skillsdbg
command as its own Bash call, not chained with `;`, `&&` or a pipe, and use
`--json` (overview, `show`) or `--format json` (`check`) instead of piping
into another program.

## Find the problem skills

```sh
skillsdbg
```

One row per skill (project skills, and personal ones in ~/.claude/skills
that have problems; `--all` shows every one): where it loads from, tokens
always in context (LISTED), tokens when it runs (ON RUN), and the top
problem. It ends with the commands to run next.

## See what the model reads

```sh
skillsdbg show <skill> <arguments as the user would type them>
```

Prints the rendered text with placeholders filled in. `!`commands`` are shown
but not run; add `--exec` to run them in the current directory - ask the user
first, since they are shell commands from the skill. A failing command, or one
the permission check wouldn't allow, aborts the whole skill in the agent;
`show` reports that in red, and prints nothing when piped.

Use `--json` for the full trace (`skillsdbg.trace/v1`) when you need exact
values, command output or line numbers.

## Fix it

```sh
skillsdbg check --fix
```

Applies the safe repairs (mistyped paths, YAML quoting and types, tool-name
typos, relative script paths, scripts that aren't executable) to every
project skill, prints what it changed, and lists what's left. Start with it:
the repairs are mechanical and each one is listed, so the user can review
them with `git diff`. Each remaining finding has a code, the line, and
usually the exact fix (`help:`): apply those with Edit, then run
`skillsdbg check` again until it reports no errors.

`--fix-all` also applies the fixes that change behaviour or permissions
(pre-approving commands in `allowed-tools`, escaping `\$5`): tell the user
what they do before using it. `skillsdbg check <skill>` limits the check to
one skill, `--format json` gives every finding with its edits, and
`skillsdbg check --explain <code>` explains a code.

Only fix the skills the user asked about. Personal skills in ~/.claude/skills
belong to the user: report their problems, don't edit them unless asked.

The findings that matter most at runtime:

| Code | What happens | Fix |
|---|---|---|
| `broken-link` | The agent can't open the linked file | Correct the path (help shows the nearest file) |
| `command-relative-path` | Commands run in the user's project, so `scripts/x.py` isn't found and the skill aborts | Prefix the path with `${CLAUDE_SKILL_DIR}/` |
| `command-can-abort` | Outside a git repo (etc.) the command fails and the skill aborts | Append `2>/dev/null \|\| echo "(unavailable)"` |
| `unused-argument-hint` | Arguments get appended as `ARGUMENTS: ...` at the end | Put `$ARGUMENTS` or `$0` where the input belongs |
| `dollar-number` | "costs $5" becomes an argument once there are six | Write `\$5` |
| `command-not-preapproved` | Injected commands never prompt, so outside auto mode the skill aborts | Add the suggested `Bash(…)` entry to `allowed-tools` |
| `invalid-yaml` / `unquoted-brackets` | The frontmatter is ignored | Quote the value |

## Walk through a run

`skillsdbg step <skill> <arguments> --no-pause` prints each phase: the
listing line, the arguments, every placeholder, every command, and the final
text. Use it to explain to the user how the agent processes their skill.

## New skills

`skillsdbg new <name>` creates `.claude/skills/<name>/SKILL.md` that passes
`check`. Then edit the description: it is the only text the agent sees before
the skill runs.

## As an MCP server

`skillsdbg mcp` serves the same as tools, all returning JSON:
`skillsdbg_overview`, `skillsdbg_check`, `skillsdbg_fix`, `skillsdbg_render`,
`skillsdbg_exec` (runs the commands: ask first) and `skillsdbg_explain`. `skillsdbg setup` installs this skill into the project
and prints the commands that register the server with Claude Code and Codex.

Always show the user the command you ran and the relevant lines of output.
