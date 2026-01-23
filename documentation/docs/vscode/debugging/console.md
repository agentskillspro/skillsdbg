# Debug Console

The Debug Console provides an interactive REPL for inspecting and modifying template state during a debug session. You can evaluate expressions, inspect variables, and observe context changes in real time.

---

## Accessing the Debug Console

Open the Debug Console during an active debug session:

- Press ++ctrl+shift+y++
- Or click the **Debug Console** tab in the bottom panel
- Or use the Command Palette: "Debug: Focus on Debug Console View"

---

## Evaluating Expressions

Type expressions in the console input to evaluate them against the current template context.

### Variable Inspection

```
> user.name
"Alice"

> user.is_premium
true

> items | length
5

> config.model
"gpt-4"
```

### Template Expressions

Evaluate full template expressions using `{{ }}` syntax:

```
> {{ user.name | upper }}
"ALICE"

> {{ items | join(", ") }}
"apple, banana, cherry, date, elderberry"

> {% if user.is_premium %}premium{% else %}free{% endif %}
"premium"
```

### Complex Expressions

```
> user
{
  "name": "Alice",
  "is_premium": true,
  "joined": "2024-01-15",
  "preferences": {
    "language": "en",
    "theme": "dark"
  }
}

> items[0]
"apple"

> loop
{
  "index": 3,
  "index0": 2,
  "first": false,
  "last": false,
  "length": 5
}
```

---

## Commands

The Debug Console supports special commands prefixed with a dot:

| Command | Description |
|---------|-------------|
| `.context` | Show the full template context |
| `.rules` | List all rules and their evaluation state |
| `.trace` | Show the current trace timeline |
| `.provider` | Show current provider configuration |
| `.response` | Show the last LLM response |
| `.breakpoints` | List all active breakpoints |
| `.set <var> <value>` | Modify a variable in the context |
| `.help` | Show available commands |

### Example Usage

```
> .context
Template Context:
  user.name = "Alice"
  user.is_premium = true
  query = "What is machine learning?"
  config.provider = "openai"
  config.model = "gpt-4"

> .rules
Rules:
  [evaluated] main (line 1)
  [current]   process_query (line 8)
  [pending]   format_response (line 20)

> .provider
Provider: openai
Model: gpt-4
Temperature: 0.7
Max Tokens: 1024

> .set user.name "Bob"
Updated: user.name = "Bob"
```

---

## Inspecting Variables

### Scope Navigation

Variables are organized by scope. Use dot notation to navigate:

```
> .context
Template Context:
  user: {Object}
  query: "What is..."
  items: [Array(5)]
  config: {Object}

> user
{
  "name": "Alice",
  "is_premium": true,
  ...
}

> user.preferences.language
"en"
```

### Provider Response Inspection

After a provider call, inspect the response:

```
> .response
{
  "content": "Machine learning is a subset of AI...",
  "model": "gpt-4",
  "usage": {
    "prompt_tokens": 150,
    "completion_tokens": 89,
    "total_tokens": 239
  },
  "finish_reason": "stop",
  "latency_ms": 1523
}

> .response.content | length
42

> .response.usage.total_tokens
239
```

---

## Context Changes

The Debug Console tracks and displays context changes as the template evaluates:

### Automatic Notifications

When variables change during stepping, the console shows notifications:

```
[Step] Entering rule: process_query
[Context] query = "What is machine learning?"
[Step] Provider call: openai/gpt-4
[Context] response.content = "Machine learning is..."
[Context] response.usage.total_tokens = 239
[Step] Entering rule: format_response
```

### Watching Expressions

Add watch expressions that are re-evaluated on every step:

```
> .watch user.name
Watching: user.name

> .watch items | length
Watching: items | length

> .watches
Watch Expressions:
  1. user.name = "Alice"
  2. items | length = 5
```

!!! tip "Watch vs. Variables View"
    Watch expressions in the console are equivalent to adding watches in the Variables view sidebar. They stay in sync -- adding a watch in either location updates both.

---

## Modifying Context

You can modify template variables during debugging to test different scenarios:

```
> .set user.is_premium false
Updated: user.is_premium = false

> .set temperature 0.9
Updated: temperature = 0.9

> .set items ["x", "y", "z"]
Updated: items = ["x", "y", "z"]
```

!!! warning "Context Modification"
    Modifying variables during a debug session affects subsequent template evaluation. This is useful for testing but does not persist after the session ends.

---

## History and Autocomplete

### Command History

Navigate previous commands with:

- ++up++ -- Previous command
- ++down++ -- Next command

### Autocomplete

The console provides autocomplete for:

- Variable names from the current context
- Dot-commands (`.context`, `.rules`, etc.)
- Filter names (`upper`, `lower`, `length`, etc.)
- Object properties after typing a dot

Press ++tab++ to accept a suggestion.

---

## Output Formatting

The console formats output based on type:

| Type | Display |
|------|---------|
| String | Green, quoted |
| Number | Blue |
| Boolean | Purple |
| Object | Expandable tree |
| Array | Expandable list with indices |
| Null/Undefined | Grey, italic |
| Error | Red with stack trace |

### Expanding Objects

Click the expand arrow next to objects and arrays to drill into their structure:

```
> user
v {Object}
  > name: "Alice"
  > is_premium: true
  v preferences: {Object}
    > language: "en"
    > theme: "dark"
```

---

## Error Handling

When an expression evaluation fails, the console shows the error:

```
> undefined_var.property
Error: Variable 'undefined_var' is not defined in the current context

> items | nonexistent_filter
Error: Unknown filter 'nonexistent_filter'. Available: upper, lower, trim, length, join, ...

> {{ if malformed }}
Error: Parse error at column 4: Expected expression, found keyword 'if'
```

---

## Console Settings

```json
{
  "promptdbg.console.showContextChanges": true,
  "promptdbg.console.maxOutputLength": 5000,
  "promptdbg.console.historySize": 100
}
```

| Setting | Default | Description |
|---------|---------|-------------|
| `showContextChanges` | `true` | Show automatic context change notifications |
| `maxOutputLength` | `5000` | Truncate output longer than this |
| `historySize` | `100` | Number of commands to keep in history |
