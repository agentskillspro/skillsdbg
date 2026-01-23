---
icon: material/file-code
---

# Your First Prompt

This walkthrough guides you through creating a `.prompt.rtpl` file, adding rules and breakpoints, running a debug session, and understanding the output.

---

## Creating the Template File

Create a file named `hello.prompt.rtpl` with the following content:

```text title="hello.prompt.rtpl" linenums="1"
// @provider openai model=gpt-4 // (1)!
// @rule RULE:GREETING // (2)!
// @condition COND:HAS_NAME user_name != "" // (3)!
// @breakpoint RULE:GREETING // (4)!

You are a friendly assistant who greets users warmly.

{% if user_name %} // (5)!
Hello, {{ user_name }}! How can I help you today? // (6)!
{% else %}
Hello! What is your name?
{% endif %}

{{ extra_instructions }}
```

1. **Provider annotation** -- tells PromptDbg which LLM provider and model to use
2. **Rule declaration** -- names a semantic rule that the analysis engine tracks
3. **Condition declaration** -- defines a testable condition tied to context variables
4. **Breakpoint** -- halts execution when `RULE:GREETING` is evaluated
5. **Control flow** -- Jinja2-style block tag for conditional logic
6. **Variable interpolation** -- inserts the value of `user_name` from the context

---

## Template Syntax Overview

PromptDbg templates use a syntax inspired by Jinja2/Tera with prompt-specific annotations:

### Variables and Expressions

| Syntax | Purpose | Example |
|--------|---------|---------|
| `{{ var }}` | Variable interpolation | `{{ user_name }}` |
| `{% if %}` | Conditional block | `{% if verbose %}...{% endif %}` |
| `{% for %}` | Loop block | `{% for item in list %}...{% endfor %}` |
| `// @annotation` | PromptDbg metadata | `// @rule RULE:NAME` |

### Annotation Types

!!! info "Annotations are comments with special meaning"

    Annotations start with `// @` and are parsed by the SLM compiler to build the prompt IR. They do not appear in the rendered output sent to the LLM.

| Annotation | Syntax | Purpose |
|------------|--------|---------|
| `@provider` | `// @provider <name> [key=value...]` | Set LLM provider and model |
| `@rule` | `// @rule RULE:<NAME>` | Declare a named semantic rule |
| `@condition` | `// @condition COND:<NAME> <expr>` | Declare a testable condition |
| `@breakpoint` | `// @breakpoint <RULE\|COND>:<NAME>` | Set a breakpoint on a rule or condition |
| `@context` | `// @context <path.json>` | Link a default context file |

---

## Providing Context

Breakpoints and conditions evaluate against a **context** -- a set of key-value pairs passed to the template engine. You can provide context in several ways:

=== "Inline JSON"

    Pass context directly on the command line:

    ```bash
    promptdbg debug hello.prompt.rtpl \
      --context '{"user_name": "Alice", "extra_instructions": "Be concise."}'
    ```

=== "Context File"

    Create a JSON file and reference it:

    ```json title="hello.context.json"
    {
      "user_name": "Alice",
      "extra_instructions": "Be concise."
    }
    ```

    ```bash
    promptdbg debug hello.prompt.rtpl --context hello.context.json
    ```

=== "Annotation Link"

    Add a `@context` annotation to the template itself:

    ```text title="hello.prompt.rtpl (header)"
    // @context hello.context.json
    ```

    Then run without `--context`:

    ```bash
    promptdbg debug hello.prompt.rtpl
    ```

---

## Running the Debug Session

=== "VS Code"

    1. Open `hello.prompt.rtpl` in VS Code
    2. Press ++f5++ to start debugging
    3. The extension auto-detects your provider and launches a DAP session
    4. Execution halts at the `RULE:GREETING` breakpoint

    !!! tip "Launch Configuration"

        For repeated sessions, create a `.vscode/launch.json`:

        ```json title=".vscode/launch.json"
        {
          "version": "0.2.0",
          "configurations": [
            {
              "type": "promptdbg",
              "request": "launch",
              "name": "Debug Current Prompt",
              "program": "${file}",
              "context": "${workspaceFolder}/hello.context.json"
            }
          ]
        }
        ```

=== "CLI"

    ```bash
    promptdbg debug hello.prompt.rtpl \
      --context '{"user_name": "Alice", "extra_instructions": "Be concise."}' \
      --verbose
    ```

=== "CLI (run without breakpoints)"

    ```bash
    promptdbg run hello.prompt.rtpl \
      --context '{"user_name": "Alice", "extra_instructions": "Be concise."}'
    ```

---

## Understanding the Output

When you run a debug session, PromptDbg produces a structured execution trace:

```text title="Example trace output"
[TRACE] Template rendered successfully (14 tokens)
[TRACE] IR generated: 1 rule, 1 condition, 1 breakpoint
[BREAK] Hit breakpoint on RULE:GREETING (line 2)
  -> Rule evaluated: RULE:GREETING = active
  -> Condition evaluated: COND:HAS_NAME = true (user_name = "Alice")
[TRACE] Sending prompt to provider: openai/gpt-4
[TRACE] Response received (23 tokens, 340ms)
[TRACE] Execution complete. Trace saved to .promptdbg/traces/hello-<timestamp>.json
```

### Trace Components

| Component | Description |
|-----------|-------------|
| `[TRACE]` | Informational execution events |
| `[BREAK]` | Breakpoint hit -- execution paused |
| `[WARN]` | Non-fatal issues (missing optional vars, deprecated annotations) |
| `[ERROR]` | Fatal errors that abort execution |

### What Happens at a Breakpoint

When execution halts at a breakpoint:

1. The current state of all rules and conditions is displayed
2. The rendered prompt text up to that point is available for inspection
3. You can inspect variable values in the current context

!!! note "Stepping Controls (VS Code)"

    In VS Code, use the debug toolbar:

    - ++f5++ **Continue** -- resume execution
    - ++f10++ **Step Over** -- advance to the next rule
    - ++f11++ **Step Into** -- enter a nested template

---

## Rendered Output

Use the `render` command to see what the LLM actually receives, without sending it:

```bash title="Render without calling the provider"
promptdbg render hello.prompt.rtpl \
  --context '{"user_name": "Alice", "extra_instructions": "Be concise."}'
```

```text title="Rendered output"
You are a friendly assistant who greets users warmly.

Hello, Alice! How can I help you today?

Be concise.
```

!!! tip "Use `render` for rapid iteration"

    The `render` command is free (no API calls) and instant. Use it to verify variable substitution and conditional logic before running a full debug session.

---

## Next Steps

- [CLI Quick Reference](cli-quickref.md) -- See all available commands at a glance
- [Configuration](configuration.md) -- Customize provider and analysis settings
- [Template Syntax Guide](../guide/templates/index.md) -- Full template language reference
