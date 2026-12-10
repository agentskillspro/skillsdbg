# Demo project

Five skills, each showing a different way a skill goes wrong when it runs.
Try them:

```sh
cd examples/demo
skillsdbg                         # the overview
skillsdbg check                   # every problem, with the fix
skillsdbg show deploy prod        # what the model reads
skillsdbg step deploy prod        # walk through a run
```

| Skill | What's wrong |
|---|---|
| `fix-issue` | Almost clean: it passes `$issue` into a shell command, so whatever the user types runs as shell source (`command-argument`) |
| `release-notes` | Runs `scripts/group_commits.py` by relative path; commands run in your project, so it fails and the whole skill aborts |
| `deploy` | Links to a runbook that doesn't exist, leaves `$1` empty when no region is given, unquoted `argument-hint`, script not executable |
| `code-review` | Fine, but the `git diff` command aborts the skill outside a git repository |
| `pricing-faq` | "Plans start at $5": `$5` is an argument placeholder, replaced once someone passes six arguments |

`release-notes` (`show release-notes v1.0 --exec`) and `code-review` need a
git repository with history and a `v1.0` tag to run their commands; the
site's screenshot script builds one in a temporary folder.
