# @agentskillspro/skillsdbg

**See exactly what your agent receives when a skill runs.**

```sh
npx @agentskillspro/skillsdbg
```

Running it in a project finds every skill Claude Code would load
(`.claude/skills/` and `~/.claude/skills/`), shows what each one costs in
tokens and reports what's broken. Then look at one skill the way the agent
does:

```sh
# the exact text the agent gets for "/my-skill fix the login bug"
npx @agentskillspro/skillsdbg show .claude/skills/my-skill/SKILL.md fix the login bug

# walk through it: frontmatter, argument substitution, !`commands`, resources
npx @agentskillspro/skillsdbg step .claude/skills/my-skill/SKILL.md fix the login bug

# share what the agent received, e.g. in an issue or PR
npx @agentskillspro/skillsdbg share .claude/skills/my-skill/SKILL.md fix the login bug
```

Nothing runs unless you ask: shell lines like `` !`git status` `` are shown,
not executed, unless you pass `--exec`.

This package installs a prebuilt native binary for your platform: Linux
(x64, arm64), macOS (x64, arm64) or Windows (x64). You can also install with
`cargo install skillsdbg`, with
`curl -fsSL https://github.com/agentskillspro/skillsdbg/releases/latest/download/install.sh | sh`,
or from the [releases page](https://github.com/agentskillspro/skillsdbg/releases).
Set `SKILLSDBG_BINARY` to run a binary you built yourself through this wrapper.

Docs: <https://skillsdbg.agentskillspro.com> · Source: <https://github.com/agentskillspro/skillsdbg> · MIT
