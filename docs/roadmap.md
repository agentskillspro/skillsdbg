# Roadmap

Where skillsdbg is going next. Open an issue to argue for something.

## Next

- **More agents.** Check and render skills the way Codex, Cursor and other
  agents that read the Agent Skills format load them, where they differ from
  Claude Code (discovery folders, supported fields, command syntax).
- **Plugin skills.** Resolve `${CLAUDE_PLUGIN_ROOT}` and plugin-level
  settings when a skill lives inside a plugin.
- **Diff two runs.** `skillsdbg diff` to compare what the model reads before
  and after an edit, or between two argument sets.
- **Watch mode.** `skillsdbg show --watch` to re-render on every save in a
  terminal next to the editor.
- **Shared-run comments.** Discuss a shared run on its page.

## Done

- Skill-first CLI (`show`, `step`, `run`, `check`, `new`), language server
  and debug adapter for SKILL.md, sharing, and the `skillsdbg.trace/v1` format.
