# skillsdbg

**See what your Agent Skill sends to the model, rendered the way Claude Code renders it, and fix what breaks it before your users hit it.**

[![crates.io](https://img.shields.io/crates/v/skillsdbg.svg)](https://crates.io/crates/skillsdbg)
[![npm](https://img.shields.io/npm/v/@agentskillspro/skillsdbg.svg)](https://www.npmjs.com/package/@agentskillspro/skillsdbg)
[![CI](https://github.com/agentskillspro/skillsdbg/actions/workflows/ci.yml/badge.svg)](https://github.com/agentskillspro/skillsdbg/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Run it in any project. No account, nothing to configure (`npx` downloads it the first time):

    npx @agentskillspro/skillsdbg

![Animation: running skillsdbg in a project lists five skills and their problems, skillsdbg show deploy prod shows the text the model reads with $1 left as written and an unlinked runbook, and skillsdbg check deploy points a caret at the broken link with "did you mean references/runbook.md"](.github/assets/quickstart.gif)

A skill is a SKILL.md file the agent turns into text for the model: it fills
in `$ARGUMENTS` and `$0`, runs the `` !`commands` ``, and hands over the
result. You never see that text, so you can't see when it's wrong.
skillsdbg follows [Claude Code's documented rules](https://code.claude.com/docs/en/skills)
to render it locally, and shows you:

- what the model reads, with every filled-in value highlighted;
- the command that fails on someone else's machine and aborts the skill;
- what each skill costs in context, before it runs and when it runs;
- every problem with its line and the exact fix;
- and, new: the same in your editor, as you type, with a debugger.

![skillsdbg listing five project skills: two broken (a link to a runbook that doesn't exist, a command that runs a script by relative path), two with warnings (an argument pasted into a shell command, a $5 in prose), one clean, with the tokens each costs at startup and when it runs](.github/assets/overview.png)

## New: edit skills like a program

A skill takes arguments, runs shell commands, reads files and branches on
what it finds. That's a program, so skillsdbg gives it what programs get:
a language server and a debugger. Install the VS Code extension
(`agentskillspro.skillsdbg`), or point any editor at `skillsdbg lsp` and
`skillsdbg dap`.

![Animation in VS Code: deploy/SKILL.md opens and squiggles appear under the broken runbook link, the unquoted argument-hint and the script path; the preview beside it shows what the agent receives for /deploy prod eu-west-1; Ctrl+. applies "Change link to references/runbook.md", the squiggle goes, and on save the preview updates and the issue count drops from 5 to 3](.github/assets/editor.gif)

**Problems as you type, fixed in one click.** Every finding from
`skillsdbg check` shows up as you write: the broken link, the command that
aborts outside a git repository, the `$5` that becomes an argument. Most come
with a quick fix (correct the path, quote the value, use
`${CLAUDE_SKILL_DIR}/`, pre-approve the command), and only pure repairs are
marked safe to apply automatically.

![VS Code with deploy/SKILL.md open: a red squiggle under references/runbok.md and its hover saying it doesn't exist so the agent can't open it, "Did you mean references/runbook.md?" (VS Code's own link check appears below it), and the Problems panel listing skillsdbg's broken-link, unquoted-brackets, script-not-executable and orphan-file findings with their help lines](.github/assets/editor-diagnostics.png)

**Know what every line becomes.** Hover a placeholder to see its value for
the arguments you'd pass, a command to see whether the permission check
lets it run (and why not), a link to see whether the file exists and what it
costs, the description to see the one line the agent reads before choosing
the skill.

![Hover on !`git branch --show-current` in VS Code: the command-can-abort finding with the `2>/dev/null || echo "(unavailable)"` fix, what an injected command does, "Permission check: allowed (by allowed-tools, your settings or the read-only commands)", and when a failure aborts the whole skill](.github/assets/editor-hover.png)

**Complete instead of guess.** Frontmatter fields and their values, tool
names (including the exact `Bash(…)` entry your commands need),
`$ARGUMENTS`, named arguments, `${CLAUDE_…}` variables, and file paths
inside the skill folder. Go-to-definition opens the linked file.

![Completion at allowed-tools in VS Code: the first suggestion is Bash(kubectl get *), labelled "pre-approves `kubectl get pods -n $0`", the command the skill injects further down, followed by the built-in tool names](.github/assets/editor-completion.png)

**See what the model gets, live.** Open the preview beside the skill, type
the arguments, and watch the rendered text update on every save, with an
abort banner when a command would stop the skill.

![VS Code split view: deploy/SKILL.md on the left, and on the right "deploy · what the agent receives (commands run)" for prod eu-west-1: "# Deploy to prod", "Region: eu-west-1", "Current branch: main" and the script path expanded to the skill folder; the status bar reads 62 tokens · 5 issues](.github/assets/editor-preview.png)

**Set a breakpoint on a command.** Press F5 on a SKILL.md: the run stops
before the `` !`command` `` on your breakpoint line, with the arguments,
every placeholder, the command after substitution, its permission verdict
and the results so far in the Variables view. Step to the next phase or
command, or stop (which kills the running command).

![Debugging /release-notes v1.0 in VS Code: stopped at a breakpoint on line 12, !`git log --oneline $0..HEAD`; the Variables view shows $ARGUMENTS and $0 = "v1.0", and the Command scope: about to run "git log --oneline v1.0..HEAD", as written with $0, cwd, permission allowed, will run with a 120 s timeout; the Debug Console shows the listing line, the arguments and the body substitutions](.github/assets/editor-debug.png)

**Any editor.** The extension starts `skillsdbg lsp` and `skillsdbg dap`
for you. Elsewhere, for example Neovim:

```lua
vim.lsp.config('skillsdbg', { cmd = { 'skillsdbg', 'lsp' }, filetypes = { 'markdown' } })
vim.lsp.enable('skillsdbg')
```

Helix, Zed and debugger setup: [docs/lsp-dap.md](docs/lsp-dap.md) and
[the editor guide](https://skillsdbg.agentskillspro.com/docs/editor/).

## Install

    npx @agentskillspro/skillsdbg            # run without installing
    cargo install skillsdbg                   # from crates.io
    curl -fsSL https://github.com/agentskillspro/skillsdbg/releases/latest/download/install.sh | sh

One static binary for Linux, macOS and Windows. The VS Code extension is
[`agentskillspro.skillsdbg`](editors/vscode/).

## What do you need?

### "What does the model actually get when my skill runs?"

    skillsdbg show deploy prod

![skillsdbg show rendering the deploy skill for /deploy prod: $0 filled with prod, $1 left as written because no second argument was given, the git command shown where its output will go, and the runbook listed as an on-demand file nothing mentions](.github/assets/show-dry.png)

You get the text the agent builds, with the values it filled in highlighted.
Placeholders that got nothing are marked: a missing `$1` stays as written,
a missing named argument is empty. Commands are shown, not run. Files the skill
links to are listed with their size: the agent opens them only if it
decides to, so they don't cost anything until then. Pipe it to get just the
text: `skillsdbg show deploy prod > what-claude-sees.md`.

### "It works on my machine, and fails for everyone else"

    skillsdbg show release-notes v1.0 --exec

![Animation: skillsdbg show release-notes v1.0 --exec runs the skill's commands; the python3 scripts/group_commits.py command fails because the path is relative and a red banner says the agent would abort the skill; the line is changed to use ${CLAUDE_SKILL_DIR}, and the rerun succeeds](.github/assets/abort-fix.gif)

`--exec` runs the skill's commands the way the agent does: in your project
folder, not the skill's. A command that fails aborts the whole skill, and
the model never sees any of it. skillsdbg shows which command, its error,
and the line to fix. Here, `scripts/group_commits.py` has to be
`${CLAUDE_SKILL_DIR}/scripts/group_commits.py`; after that change the rerun
goes through. [The full output as a still image](.github/assets/show.png).

### "Why does it still say $1?"

    skillsdbg step deploy prod

![skillsdbg step walking through the deploy skill: its listing line (hidden from the model because of disable-model-invocation), the arguments with $1 not given, each placeholder and what it became, the command, and the final text](.github/assets/step.png)

Walk through a run the way the agent processes it: the one line the agent
sees before choosing the skill (or that it's hidden), how your arguments split into `$0`, `$1`
and named arguments, every placeholder and what it became, each command,
and the final text. With `--exec`, it pauses before each command like a
breakpoint: run it, skip it, or stop.

![Animation: skillsdbg step release-notes v1.0 --exec moves through the phases with Enter, pauses before each command with "run, skip, run all, stop", runs it and shows its result, and ends on the abort](.github/assets/step.gif)

### "Tell me what's wrong and how to fix it"

    skillsdbg check deploy

![skillsdbg check printing compiler-style findings for the deploy skill: a broken link with a caret under the path and "did you mean references/runbook.md", an unquoted argument-hint, and a script that isn't executable](.github/assets/check.png)

Every finding has a code, the line, and usually the exact change.
`skillsdbg check --fix` applies the safe ones (paths, YAML quoting, tool-name
typos, script paths) and lists what's left; `--fix-all` also applies the ones
that change behaviour, like pre-approving a command. The findings that bite
at runtime:

| You wrote | What happens | Code |
|---|---|---|
| `[runbook](references/runbok.md)` | The agent can't open it | `broken-link` |
| `` !`python3 scripts/x.py` `` | Not found in the user's project; the skill aborts | `command-relative-path` |
| `` !`git branch --show-current` `` | Outside a git repository, the skill aborts | `command-can-abort` |
| `` !`npm test` `` with no `allowed-tools` entry | Injected commands never prompt: outside auto mode the skill aborts | `command-not-preapproved` |
| `` !`gh pr view $0` `` | The user's input becomes shell source, quoted or not | `command-argument` |
| `argument-hint` but no `$ARGUMENTS` | The input is appended at the very end | `unused-argument-hint` |
| `Plans start at $5` | With six or more arguments, `$5` becomes the sixth | `dollar-number` |
| `argument-hint: [env] [region]` | Not valid YAML; strict agents drop the frontmatter | `unquoted-brackets` |
| `Deploy to {{ env }}` left by a generator | The agent reads the token as written | `unrendered-template` |

Every check: [skillsdbg.agentskillspro.com/docs/checks](https://skillsdbg.agentskillspro.com/docs/checks/),
or `skillsdbg check --explain <code>`.

### "Stop broken skills reaching main"

```yaml
# .github/workflows/skills.yml
name: skills
on: [pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: agentskillspro/skillsdbg@v0
```

![A rendering of how GitHub shows the annotations from skillsdbg check --format github (drawn from the real output, not a screenshot of github.com): an error on the broken link and on the relative script path, a warning on the unquoted argument-hint](.github/assets/ci.png)

Errors fail the job and show up on the pull request's lines, and the full
report goes to the job summary. Inputs: `strict: true` fails on warnings too,
`target` checks one skill or folder, `working-directory` sets the project
root, and `version` pins a release (or `source` builds from the action's
checkout). Until the first release is tagged, use `@main`. On any other CI,
run `npx -y @agentskillspro/skillsdbg check --format github` (add `--strict`
for warnings).

### "Send a teammate exactly what I saw"

    skillsdbg login
    skillsdbg share release-notes v1.0 --exec

![The shared-run page on skillsdbg.agentskillspro.com: the /release-notes v1.0 invocation, the abort banner, the partial render that was never sent to the model, the commands with their exit codes, and the findings](.github/assets/share-viewer.png)

`share` uploads one run and prints a link anyone can open for 90 days. Before
uploading, it says what the link will contain and where it's going, and masks
values that look like keys or tokens in every field. Masking is best-effort:
`skillsdbg share … --dry-run` prints exactly what would be sent. To share a run
you already looked at, save it and share the file:
`skillsdbg show release-notes v1.0 --exec --json > run.json`, then
`skillsdbg share --trace run.json`.

It needs a free AgentSkillsPro account; if you're already logged in to
[pruf](https://pruf.agentskillspro.com) or [serum](https://serum.agentskillspro.com)
on the same API, skillsdbg uses that login.

**Without an account, everything else works the same.**

### "Send it to a model and see what it does"

    ANTHROPIC_API_KEY=… skillsdbg run fix-issue 42

Renders the skill and sends it to a model with your own key (Anthropic or
OpenAI), or to a local Ollama with `SKILLSDBG_PROVIDER=local`. For any other
OpenAI-compatible server: `SKILLSDBG_PROVIDER=custom SKILLSDBG_ENDPOINT=… SKILLSDBG_MODEL=…`. Add `--prompt "fix the login redirect"` to see
how the model handles the skill after a user request.

### "Start a new skill the right way"

    skillsdbg new triage-bug

Creates `.claude/skills/triage-bug/SKILL.md` that passes `check`, with
examples of commands and linked files in a comment. Add `--personal` for
`~/.claude/skills`.

### "Let my agent find and fix its own skills"

    npx @agentskillspro/skillsdbg setup

Installs the skillsdbg skill into `.claude/skills` (Claude Code) and
`.agents/skills` (Codex and other agents), so when you ask your agent to
check, preview or fix a skill, it reaches for skillsdbg on its own. Add
`--personal` to install it for every project.

For agents that prefer tools to a shell, `skillsdbg mcp` is an MCP server
with the same checks, previews and fixes, all returning JSON:

    claude mcp add skillsdbg -- skillsdbg mcp
    codex mcp add skillsdbg -- skillsdbg mcp

Every command an agent needs also speaks JSON: `skillsdbg --json`,
`check --format json`, `show --json`.

We test this with real agents on the demo skills
([`scripts/agent-test.sh`](scripts/agent-test.sh)). Given only "these skills
fail, fix them", with skillsdbg installed by `setup` and never mentioned,
Codex and Claude Code found the skill and fixed every error and warning in
every run.

## How the agent runs a skill

skillsdbg follows the [Claude Code skills documentation](https://code.claude.com/docs/en/skills).
Token counts are estimates (about four characters per token).

1. **Before it runs**, only one line per skill is in context: the name (the
   folder name if unset), and the description plus `when_to_use`, cut at 1536
   characters. Without a description, the body's first line is used.
   `disable-model-invocation: true` removes even that line. Personal skills
   win over project skills with the same name, and `.claude/skills` folders
   in parent directories up to the repository root are loaded too.
2. **When it runs**, arguments are split like a shell would split them.
   `$ARGUMENTS` is everything, `$0` or `$ARGUMENTS[0]` is the first, and
   `arguments: [issue]` names them (`$issue`). A missing `$1` stays as
   written, and a missing named argument is empty. `\$1` is a literal `$1`.
   `${CLAUDE_SKILL_DIR}`, `${CLAUDE_SESSION_ID}` and `${CLAUDE_PROJECT_DIR}`
   are filled in, even inside the inserted arguments. If no placeholder
   received an argument, the arguments are appended as `ARGUMENTS: …`.
3. **Commands run** (`` !`cmd` `` at the start of a line or after a space,
   and ` ```! ` blocks; not examples inside other code fences) in your
   project folder, through bash, with stderr in the output. They never
   prompt for permission: a command that no `allowed-tools` entry,
   permission rule or read-only exemption allows stops the skill, unless
   you're in auto mode. So does the first command that fails, except exit 1
   from `grep`, `rg`, `find`, `diff`, `test`, `git diff` and `git grep`.
   Each command has 2 minutes.
4. **The model reads the result**, or nothing if the skill aborted. Linked
   files are not included; the model opens them later if it decides to.

## Privacy

The overview, `check`, and `show`/`step` without `--exec` read local files
and touch nothing else; `new` also writes the skill it creates. Beyond that:

- `--exec` runs the skill's commands on your machine, as you; they can read
  files and use the network, like any shell command.
- `run`, and the `prompt` commands that analyze or fix templates, send text to
  the model provider you configured.
- `login`, `whoami`, `logout` and `share` talk to AgentSkillsPro; `share`
  uploads one masked run (see above).

## Prompt templates

skillsdbg also debugs `.prompt.rtpl` prompt templates (the project it grew
out of): `skillsdbg prompt render|debug|analyze|coverage|mutate|test …`.
See [prompt templates](https://skillsdbg.agentskillspro.com/docs/prompt-templates/)
and [`examples/prompts`](examples/prompts/).

## Try it on the demo

[`examples/demo`](examples/demo/) has five skills, each broken in a
different, realistic way:

    cd examples/demo && skillsdbg

## Docs

[skillsdbg.agentskillspro.com/docs](https://skillsdbg.agentskillspro.com/docs/):
getting started, CLI reference, all checks, editor setup, CI, the JSON trace
format, and sharing.

## Development

    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings
    cargo run -p skillsdbg -- show examples/demo/.claude/skills/deploy prod

Architecture and crate layout: [docs/architecture.md](docs/architecture.md).
Contributing: [CONTRIBUTING.md](CONTRIBUTING.md).

---

skillsdbg is part of [AgentSkillsPro](https://www.agentskillspro.com), alongside:

- [pruf](https://pruf.agentskillspro.com): does your skill fire when it should?
- [kungfu](https://kungfu.agentskillspro.com): is it safe to install?
- [serum](https://serum.agentskillspro.com): which model should run it?
- [promptel](https://promptel.agentskillspro.com): can I write this prompt once and ship it anywhere?

MIT licensed.
