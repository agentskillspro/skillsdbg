# Trace Panel

The Trace Panel provides a visual timeline of template evaluation, showing each step of the debugging process including rule evaluations, condition checks, provider calls, and partial answers.

---

## Overview

The Trace Panel appears as a dedicated view in the Debug sidebar during an active debug session. It displays:

- A chronological timeline of evaluation steps
- Rule hit counts and execution durations
- Provider call details and responses
- Partial answer accumulation

---

## Opening the Trace Panel

The Trace Panel opens automatically when a debug session starts. You can also:

- Click the **Trace** tab in the Debug sidebar
- Use ++ctrl+shift+p++ and search "PromptDbg: Focus Trace Panel"
- Click the trace icon in the debug toolbar

---

## Timeline View

The timeline shows each evaluation step as a node:

```
TRACE TIMELINE
  |
  o [0ms]   Session Start
  |          program: template.prompt.rtpl
  |
  o [2ms]   Rule: main
  |          // @rule main
  |
  o [3ms]   Condition: user.exists [true]
  |          {% if user.exists %}
  |
  o [5ms]   Rule: greet_user (hit #1)
  |          // @rule greet_user
  |
  o [8ms]   Provider Call: openai/gpt-4
  |          Tokens: 150 -> 89
  |          Latency: 1523ms
  |
  o [1531ms] Response Received
  |           "Hello Alice! How can I..."
  |
  o [1533ms] Rule: format_response
  |           // @rule format_response
  |
  o [1535ms] Session Complete
             Total tokens: 239
```

### Timeline Node Types

| Node Type | Icon | Description |
|-----------|------|-------------|
| Session Start | :material-play: | Debug session initialized |
| Rule Evaluation | :material-function: | A rule is being evaluated |
| Condition Check | :material-help-circle: | A condition is tested |
| Provider Call | :material-cloud-upload: | Request sent to LLM |
| Response | :material-cloud-download: | Response received from LLM |
| Breakpoint Hit | :material-circle: | Execution paused |
| Session End | :material-stop: | Debug session completed |

---

## Step Navigation

Click any node in the timeline to navigate to that point in the evaluation:

### Navigation Controls

| Action | Shortcut | Description |
|--------|----------|-------------|
| Previous Step | ++alt+left++ | Jump to previous timeline node |
| Next Step | ++alt+right++ | Jump to next timeline node |
| First Step | ++alt+home++ | Jump to session start |
| Last Step | ++alt+end++ | Jump to latest step |
| Jump to Source | ++enter++ | Open the source location for the selected step |

### Step Details

Clicking a step shows its details in the panel below the timeline:

```
STEP DETAILS: Rule Evaluation
  Rule: greet_user
  Source: template.prompt.rtpl:12
  Hit Count: 1
  Duration: 3ms
  Context at entry:
    user.name = "Alice"
    user.is_premium = true
  Output: "Hello, Alice!"
```

---

## Rule Hit Counts

The trace panel tracks how many times each rule is evaluated during the session:

| Rule | Hits | Total Time | Avg Time |
|------|------|-----------|----------|
| `main` | 1 | 1535ms | 1535ms |
| `greet_user` | 1 | 1526ms | 1526ms |
| `format_response` | 1 | 2ms | 2ms |

!!! info "Loops and Hit Counts"
    Rules inside `{% for %}` loops accumulate hit counts. This helps identify performance bottlenecks in templates that iterate over collections.

    ```
    RULE HIT COUNTS
      process_item: 25 hits (avg 1200ms per hit)
      format_item:  25 hits (avg 2ms per hit)
    ```

---

## Partial Answers

The Trace Panel shows how the final output is assembled step by step:

### Accumulated Output

```
PARTIAL ANSWERS
  [Step 1] ""
  [Step 3] "Hello, "
  [Step 5] "Hello, Alice! "
  [Step 7] "Hello, Alice! Here is your personalized..."
  [Final]  "Hello, Alice! Here is your personalized summary: ..."
```

### Diff View

Toggle diff view to see what each step added:

```
PARTIAL ANSWERS (Diff Mode)
  [Step 3] + "Hello, "
  [Step 5] + "Alice! "
  [Step 7] + "Here is your personalized..."
```

!!! tip "Identifying Output Sources"
    Use partial answers to understand which rule or expression produced each part of the final output. Click a partial answer entry to highlight the corresponding source line.

---

## Provider Call Details

When a provider call is made, the trace panel shows detailed request/response information:

```
PROVIDER CALL #1
  Provider: openai
  Model: gpt-4
  Request:
    Messages: 3 (system + user + context)
    Temperature: 0.7
    Max Tokens: 1024
  Response:
    Content: "Machine learning is a subset of..."
    Tokens: 150 prompt + 89 completion = 239 total
    Latency: 1523ms
    Finish Reason: stop
  Cost Estimate: $0.0089
```

---

## Filtering the Timeline

Filter timeline entries by type:

| Filter | Shows |
|--------|-------|
| All | Everything |
| Rules | Only rule evaluations |
| Conditions | Only condition checks |
| Provider | Only provider calls/responses |
| Breakpoints | Only breakpoint hits |
| Output | Only partial answer changes |

### Search

Use the search box at the top of the trace panel to filter by:

- Rule name: `greet_user`
- Variable value: `Alice`
- Provider: `openai`
- Time range: `>1000ms`

---

## Exporting Traces

Export the trace for later analysis:

| Format | Command | Contents |
|--------|---------|----------|
| JSON | `PromptDbg: Export Trace (JSON)` | Full structured trace data |
| Markdown | `PromptDbg: Export Trace (Markdown)` | Human-readable summary |
| CSV | `PromptDbg: Export Trace (CSV)` | Tabular timing data |

### JSON Export Structure

```json
{
  "session": {
    "id": "sess_abc123",
    "startTime": "2024-01-15T10:30:00Z",
    "program": "template.prompt.rtpl"
  },
  "steps": [
    {
      "type": "rule",
      "name": "main",
      "timestamp": 0,
      "duration": 1535,
      "hitCount": 1,
      "context": { ... },
      "output": "..."
    }
  ],
  "summary": {
    "totalSteps": 7,
    "totalDuration": 1535,
    "totalTokens": 239,
    "providerCalls": 1
  }
}
```

---

## Configuration

```json
{
  "promptdbg.trace.enabled": true,
  "promptdbg.trace.maxSteps": 1000,
  "promptdbg.trace.showPartialAnswers": true,
  "promptdbg.trace.showProviderDetails": true,
  "promptdbg.trace.showTimestamps": true,
  "promptdbg.trace.diffMode": false
}
```

| Setting | Default | Description |
|---------|---------|-------------|
| `enabled` | `true` | Enable the trace panel |
| `maxSteps` | `1000` | Maximum steps to record |
| `showPartialAnswers` | `true` | Show accumulated output |
| `showProviderDetails` | `true` | Show full request/response details |
| `showTimestamps` | `true` | Show timestamps on timeline nodes |
| `diffMode` | `false` | Show diffs instead of full partial answers |
