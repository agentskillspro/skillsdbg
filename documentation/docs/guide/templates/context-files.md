# Context Files

Context files provide the variable data that templates consume during rendering. They define the values for every variable referenced in your `.prompt.rtpl` templates.

## `.prompt.ctx.json` Format

Context files use the `.prompt.ctx.json` extension and contain a JSON object whose keys correspond to template variable names:

```json title="greeting.prompt.ctx.json"
{
  "user": {
    "name": "Alice",
    "role": "engineer",
    "is_premium": true
  },
  "tasks": [
    { "title": "Review PR", "description": "Check latest changes" },
    { "title": "Write tests", "description": "Add unit tests for parser" }
  ],
  "debug_mode": false
}
```

This context file provides data for a template like:

```title="greeting.prompt.rtpl"
Hello, {{ user.name }}! Your role: {{ user.role }}.

{% if user.is_premium %}
Premium features enabled.
{% endif %}

Your tasks:
{% for task in tasks %}
- {{ task.title }}: {{ task.description }}
{% endfor %}
```

## JSON Structure for Template Variables

### Top-Level Keys

Each top-level key in the context JSON becomes a variable accessible in the template:

```json
{
  "name": "Alice",
  "count": 42,
  "active": true
}
```

These are accessed as `{{ name }}`, `{{ count }}`, and `{{ active }}`.

### Nested Objects

Nested objects enable dot-path access in templates:

```json
{
  "user": {
    "name": "Alice",
    "contact": {
      "email": "alice@example.com",
      "phone": "+1-555-0100"
    },
    "preferences": {
      "theme": "dark",
      "language": "en"
    }
  }
}
```

Accessed as `{{ user.name }}`, `{{ user.contact.email }}`, `{{ user.preferences.theme }}`, etc.

### Arrays

Arrays are used with `{% for %}` loops:

```json
{
  "items": ["apple", "banana", "cherry"],
  "records": [
    { "id": 1, "value": "first" },
    { "id": 2, "value": "second" }
  ]
}
```

### Supported Value Types

| JSON Type | Template Type | Example |
|-----------|--------------|---------|
| String | `string` | `"hello"` |
| Number | `number` | `42`, `3.14` |
| Boolean | `boolean` | `true`, `false` |
| Array | `array` | `[1, 2, 3]` |
| Object | `object` | `{"key": "value"}` |
| Null | `null` | `null` |

!!! note "Null Values"
    Use `null` for optional variables that may not have a value. This prevents `MissingVariable` errors while producing no output when interpolated.

## CLI Usage

### `--context` Flag

Pass inline JSON context directly on the command line:

```bash
promptdbg render template.prompt.rtpl \
  --context '{"name": "Alice", "role": "admin"}'
```

This is useful for quick tests and scripting.

### `--context-file` Flag

Reference a context file by path:

```bash
promptdbg render template.prompt.rtpl \
  --context-file template.prompt.ctx.json
```

You can also use an absolute path:

```bash
promptdbg render template.prompt.rtpl \
  --context-file /path/to/contexts/production.prompt.ctx.json
```

### Combining Flags

When both `--context` and `--context-file` are provided, inline context values override file values:

```bash
promptdbg render template.prompt.rtpl \
  --context-file base.prompt.ctx.json \
  --context '{"name": "Override Name"}'
```

!!! tip "Override Priority"
    The merge order is: defaults < context file < inline context. This lets you maintain a base context file and override specific values for testing.

### Multiple Context Files

You can specify multiple context files. They are merged in order, with later files taking precedence:

```bash
promptdbg render template.prompt.rtpl \
  --context-file base.prompt.ctx.json \
  --context-file overrides.prompt.ctx.json
```

## Context Resolution in VS Code

The PromptDbg VS Code extension automatically discovers and associates context files with templates using naming conventions and workspace configuration.

### Automatic Discovery

The extension looks for a context file matching the template name:

```
my-prompt.prompt.rtpl          <-- Template
my-prompt.prompt.ctx.json      <-- Auto-discovered context
```

When you open `my-prompt.prompt.rtpl`, the extension automatically loads `my-prompt.prompt.ctx.json` if it exists in the same directory.

### Workspace Configuration

Configure context resolution in your VS Code settings:

```json title=".vscode/settings.json"
{
  "promptdbg.contextPaths": [
    "./contexts",
    "./test-data"
  ],
  "promptdbg.defaultContext": "./contexts/default.prompt.ctx.json"
}
```

| Setting | Description |
|---------|-------------|
| `promptdbg.contextPaths` | Directories to search for context files |
| `promptdbg.defaultContext` | Fallback context file when no match is found |

### Context Selection UI

The VS Code extension provides a context picker in the editor toolbar when a `.prompt.rtpl` file is active:

1. Click the context indicator in the status bar
2. Select from discovered context files
3. The template preview updates immediately

!!! info "Live Reload"
    Changes to the active context file are detected automatically. The template preview re-renders when the context file is saved.

## Example Context Files

### Simple Chat Prompt

=== "Template"

    ```title="chat.prompt.rtpl"
    // @provider openai model=gpt-4

    You are {{ assistant.name }}, a {{ assistant.role }}.

    {% if assistant.instructions %}
    Special instructions: {{ assistant.instructions }}
    {% endif %}

    User: {{ user_message }}
    ```

=== "Context"

    ```json title="chat.prompt.ctx.json"
    {
      "assistant": {
        "name": "CodeHelper",
        "role": "programming assistant",
        "instructions": "Always include code examples in your responses."
      },
      "user_message": "How do I parse JSON in Rust?"
    }
    ```

### Multi-Shot Examples

=== "Template"

    ```title="few-shot.prompt.rtpl"
    // @rule RULE:FORMAT category=format

    Classify the sentiment of the following text.
    Respond with exactly one word: positive, negative, or neutral.

    {% for example in examples %}
    Text: {{ example.text }}
    Sentiment: {{ example.label }}

    {% endfor %}
    Text: {{ input_text }}
    Sentiment:
    ```

=== "Context"

    ```json title="few-shot.prompt.ctx.json"
    {
      "examples": [
        { "text": "I love this product!", "label": "positive" },
        { "text": "This is terrible.", "label": "negative" },
        { "text": "The package arrived today.", "label": "neutral" }
      ],
      "input_text": "The sunset was absolutely breathtaking."
    }
    ```

### Conditional Features

=== "Template"

    ```title="features.prompt.rtpl"
    // @condition CONDITION:PREMIUM
    // @rule RULE:TONE category=style

    Hello, {{ user.name }}.

    {% if user.is_premium %}
    As a premium member, you have access to:
    {% for feature in premium_features %}
    - {{ feature.name }}: {{ feature.description }}
    {% endfor %}
    {% else %}
    Upgrade to premium for advanced features.
    {% endif %}

    How can I help you today?
    ```

=== "Context (Premium)"

    ```json title="features.premium.prompt.ctx.json"
    {
      "user": {
        "name": "Alice",
        "is_premium": true
      },
      "premium_features": [
        { "name": "Priority Support", "description": "24/7 dedicated support" },
        { "name": "Advanced Analytics", "description": "Detailed usage reports" },
        { "name": "Custom Models", "description": "Fine-tuned model access" }
      ]
    }
    ```

=== "Context (Free)"

    ```json title="features.free.prompt.ctx.json"
    {
      "user": {
        "name": "Bob",
        "is_premium": false
      },
      "premium_features": []
    }
    ```

### Testing Edge Cases

Create context files specifically for testing boundary conditions:

```json title="edge-cases.prompt.ctx.json"
{
  "user": {
    "name": "",
    "role": null,
    "tags": [],
    "metadata": {}
  },
  "items": [],
  "count": 0,
  "flag": false,
  "deeply": {
    "nested": {
      "value": "found"
    }
  }
}
```

!!! tip "Context Files as Test Cases"
    Maintain multiple context files per template to test different scenarios:

    ```
    prompt.prompt.rtpl
    prompt.prompt.ctx.json           # Default/happy path
    prompt.empty.prompt.ctx.json     # Empty collections
    prompt.error.prompt.ctx.json     # Error conditions
    prompt.admin.prompt.ctx.json     # Admin user path
    ```

## Best Practices

1. **Name context files to match templates** -- Use the same base name with `.prompt.ctx.json` for automatic discovery.
2. **Provide all referenced variables** -- Include every variable your template uses, even if the value is `null`.
3. **Create multiple contexts per template** -- Test different branches and edge cases with separate context files.
4. **Use inline `--context` for overrides only** -- Keep full context in files for version control; use inline for quick ad-hoc testing.
5. **Validate JSON syntax** -- Malformed context files will produce parse errors. Use a JSON linter in your editor.
6. **Document context structure** -- For complex templates, add a comment in the template describing expected context shape.
