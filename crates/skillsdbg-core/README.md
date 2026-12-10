# skillsdbg-core

Render an Agent Skill (SKILL.md) the way the agent does, and find what
breaks it at runtime. This is the engine behind the
[skillsdbg](https://skillsdbg.agentskillspro.com) CLI, language server and
debug adapter.

```rust
use skillsdbg_core::{check, parse, render::{render, Invocation}};
use std::path::PathBuf;

let skill = parse("---\nname: greet\ndescription: Greet someone. Use when asked to say hi.\n---\nSay hi to $0.\n");

// What the model reads for `/greet Ada`.
// (set `exec: Exec::Run { timeout }` to run the !`commands`)
let out = render(&skill, &Invocation::new("Ada", PathBuf::from("/skills/greet"), PathBuf::from("/work")));
assert_eq!(out.output, "Say hi to Ada.\n");

// Problems, each with a code, a span and usually a fix.
assert!(check(&skill, None).is_empty());
```

- `parse`: frontmatter (with per-key spans), substitutions, `` !`commands` ``
  and links, with UTF-16 spans for editors.
- `render`: the listing line, argument splitting, substitution, commands run
  in the project folder (abort on failure), the `ARGUMENTS:` fallback, and
  the files the model can open on demand. `render_with` adds a callback
  before each command (a breakpoint).
- `check`: 32 findings with stable codes (`CHECKS` lists them).
- `trace`: the `skillsdbg.trace/v1` JSON document and secret redaction.
- `spec`: frontmatter fields, tool names and variables, with docs.

MIT licensed.
