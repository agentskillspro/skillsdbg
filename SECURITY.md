# Security

Please report vulnerabilities privately through GitHub's
[private vulnerability reporting](https://github.com/agentskillspro/skillsdbg/security/advisories/new).
Don't open a public issue.

## What skillsdbg touches

- `skillsdbg`, `check`, `show` and `step` read local files only (your
  `SKILL.md`, its frontmatter and the resources it references) and make no
  network requests.
- Shell lines in a skill (`` !`command` ``) are shown, never run, unless you
  pass `--exec`. With `--exec` they run as you, in your shell, exactly as the
  agent would run them. Only use it on skills you trust. The VS Code extension
  asks for confirmation before every `--exec` run.
- `skillsdbg run` sends the rendered skill to the model provider you
  configured (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, or a local Ollama).
- `share` is the only command that uploads anything to AgentSkillsPro, and
  only with an account. It uploads one run (the rendered text, the
  arguments, command output if you used `--exec`, the findings and the file
  list) to `api.agentskillspro.com`. Anyone with the link can read it for 90
  days. Before uploading, it shows what the link will contain, masks values
  that look like keys, tokens or private keys, and asks for confirmation.
  Masking is best-effort, so read what it shows you.
- Login credentials are stored in `~/.skillsdbg/credentials.json` with mode
  0600. `skillsdbg logout` revokes the key that `login` created.
- `skillsdbg lsp` and `skillsdbg dap` talk to your editor over stdio only.
- The `prompt` subcommands that call a model (for example `prompt run` and
  `prompt debug`) send the rendered prompt to the provider you configured,
  using the API key from your environment (`OPENAI_API_KEY`,
  `ANTHROPIC_API_KEY`, ...). `prompt render` stays local.
- `install.sh` verifies the SHA-256 checksum of the release archive before
  installing it.
