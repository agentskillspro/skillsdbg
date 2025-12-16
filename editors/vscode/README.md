# PromptDbg VS Code Extension

Debug your LLM prompts directly in VS Code.

## Features

- **Syntax Highlighting**: Full support for `.prompt.rtpl` files
- **Debugging**: Set breakpoints and step through prompt execution
- **Code Lenses**: Quick actions for debugging and running tests
- **Diagnostics**: Real-time linting of template syntax
- **Variable Inspection**: View context variables during debugging

## Quick Start

1. Open a `.prompt.rtpl` file
2. Press F5 to start debugging
3. Set breakpoints by clicking in the gutter

That's it! No configuration required.

## Requirements

- Set either `OPENAI_API_KEY` or `ANTHROPIC_API_KEY` environment variable
- The PromptDbg server binary (bundled or set `promptdbg.serverPath`)

## Extension Settings

- `promptdbg.serverPath`: Path to custom PromptDbg server binary
- `promptdbg.trace.server`: Enable LSP trace logging

## File Format

PromptDbg uses `.prompt.rtpl` files with Rust-inspired template syntax:

```
// @rule RULE:GREETING
{% if formal %}
Dear {{ name }},
{% else %}
Hey {{ name }}!
{% endif %}
```

### Annotations

- `// @rule RULE:NAME` - Define a behavior rule
- `// @condition COND:NAME` - Define a conditional
- `// @breakpoint BP:NAME` - Set a named breakpoint

### Template Syntax

- `{{ variable }}` - Variable interpolation
- `{% if condition %}...{% endif %}` - Conditionals
- `{% for item in list %}...{% endfor %}` - Loops

## Commands

- **PromptDbg: Debug Prompt** - Start debugging current file
- **PromptDbg: Run Tests** - Run tests for current file
- **PromptDbg: Analyze Prompt** - Generate IR and run linter
- **PromptDbg: Render Template** - Render template with context

## Development

```bash
# Install dependencies
npm install

# Compile
npm run compile

# Watch mode
npm run watch
```

## License

MIT
