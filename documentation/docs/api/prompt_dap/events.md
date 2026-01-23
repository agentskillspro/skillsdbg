# DAP Events

This page documents all events emitted by the PromptDbg debug server during a debug session. Events are sent asynchronously from the server to the debug client to communicate state changes.

## Lifecycle Events

### initialized

Sent after the debug adapter has finished initializing and is ready to receive configuration requests (breakpoints, etc.).

```json
{
  "event": "initialized"
}
```

**Timing:** Sent immediately after the `initialize` response.

**Client action:** Set breakpoints and send `configurationDone`.

---

### terminated

Sent when the debug session has ended (execution completed or was terminated).

```json
{
  "event": "terminated",
  "body": {
    "restart": false
  }
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `restart` | `boolean` | If `true`, the session can be restarted |

**Client action:** Clean up debug UI.

---

### exited

Sent when the debuggee process has exited.

```json
{
  "event": "exited",
  "body": {
    "exitCode": 0
  }
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `exitCode` | `number` | Exit code (0 = success, non-zero = error) |

---

## Execution Events

### stopped

Sent when execution pauses at a breakpoint, step, entry point, or exception.

```json
{
  "event": "stopped",
  "body": {
    "reason": "breakpoint",
    "threadId": 1,
    "allThreadsStopped": true,
    "hitBreakpointIds": [2],
    "description": "Paused at breakpoint on line 15 (rule: safety-check)"
  }
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `reason` | `string` | Why execution stopped |
| `threadId` | `number` | Thread that stopped (always `1`) |
| `allThreadsStopped` | `boolean` | Always `true` (single-threaded) |
| `hitBreakpointIds` | `number[]?` | IDs of breakpoints that were hit |
| `description` | `string?` | Human-readable description |

**Reason values:**

| Reason | Description |
|--------|-------------|
| `"entry"` | Stopped on entry (when `stopOnEntry` is true) |
| `"breakpoint"` | Hit a breakpoint |
| `"step"` | Completed a step operation (next/stepIn/stepOut) |
| `"exception"` | An error occurred during execution |
| `"pause"` | User-requested pause |

### Breakpoint Stop Example

```json
{
  "event": "stopped",
  "body": {
    "reason": "breakpoint",
    "threadId": 1,
    "allThreadsStopped": true,
    "hitBreakpointIds": [2],
    "description": "Conditional breakpoint: user_role == \"admin\" (true)"
  }
}
```

### Step Stop Example

```json
{
  "event": "stopped",
  "body": {
    "reason": "step",
    "threadId": 1,
    "allThreadsStopped": true,
    "description": "Step 3: Execution (rule-safety applied)"
  }
}
```

### Entry Stop Example

```json
{
  "event": "stopped",
  "body": {
    "reason": "entry",
    "threadId": 1,
    "allThreadsStopped": true,
    "description": "Stopped on entry - ready to begin execution"
  }
}
```

### Exception Stop Example

```json
{
  "event": "stopped",
  "body": {
    "reason": "exception",
    "threadId": 1,
    "allThreadsStopped": true,
    "description": "Template error at line 12: Missing variable 'user_name'"
  }
}
```

---

### continued

Sent when execution resumes after being paused.

```json
{
  "event": "continued",
  "body": {
    "threadId": 1,
    "allThreadsContinued": true
  }
}
```

---

## Output Events

### output

Sent to display text in the debug console. Used for template rendering output, rule evaluation logs, and LLM responses.

```json
{
  "event": "output",
  "body": {
    "category": "stdout",
    "output": "Rendered template (45 lines, 3 variables substituted)\n",
    "source": {
      "path": "/workspace/system.prompt"
    },
    "line": 0
  }
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `category` | `string` | Output category |
| `output` | `string` | The text to display |
| `source` | `object?` | Source file reference |
| `line` | `number?` | Line number in source |

**Category values:**

| Category | Color | Used For |
|----------|-------|----------|
| `"console"` | Default | General debug messages |
| `"stdout"` | Normal | Template output, LLM responses |
| `"stderr"` | Red | Errors and warnings |
| `"important"` | Bold | Breakpoint and rule notifications |

### Output Examples

#### Template Rendering

```json
{
  "event": "output",
  "body": {
    "category": "console",
    "output": "[Template] Rendering with 5 variables...\n"
  }
}
```

#### Variable Substitution

```json
{
  "event": "output",
  "body": {
    "category": "stdout",
    "output": "[Var] user_name = \"Alice\" (line 3)\n",
    "line": 3
  }
}
```

#### Branch Decision

```json
{
  "event": "output",
  "body": {
    "category": "console",
    "output": "[Branch] Line 8: if role == \"admin\" --> TRUE (taking if-branch)\n",
    "line": 8
  }
}
```

#### Rule Evaluation

```json
{
  "event": "output",
  "body": {
    "category": "important",
    "output": "[Rule] rule-safety: APPLIED (priority 1, category: safety)\n"
  }
}
```

#### LLM Response

```json
{
  "event": "output",
  "body": {
    "category": "stdout",
    "output": "[LLM Response]\nThe answer to your question is...\n"
  }
}
```

#### Error

```json
{
  "event": "output",
  "body": {
    "category": "stderr",
    "output": "[Error] Provider timeout after 30000ms\n"
  }
}
```

---

## Breakpoint Events

### breakpoint

Sent when the status of a breakpoint changes (verified, moved, etc.).

```json
{
  "event": "breakpoint",
  "body": {
    "reason": "changed",
    "breakpoint": {
      "id": 3,
      "verified": true,
      "line": 31,
      "message": "Adjusted to nearest node boundary"
    }
  }
}
```

**Reason values:**

| Reason | Description |
|--------|-------------|
| `"changed"` | Breakpoint status or location changed |
| `"new"` | New breakpoint was created (e.g., from suggested breakpoints) |
| `"removed"` | Breakpoint was removed |

---

## Custom PromptDbg Events

### prompt/ruleEvaluated

Custom event sent when a rule is evaluated during execution.

```json
{
  "event": "prompt/ruleEvaluated",
  "body": {
    "nodeId": "rule-safety",
    "label": "safety-check",
    "applied": true,
    "priority": 1,
    "line": 5
  }
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `nodeId` | `string` | IR node ID of the rule |
| `label` | `string?` | Human-readable label |
| `applied` | `boolean` | Whether the rule was applied |
| `priority` | `number?` | Rule priority |
| `line` | `number` | Source line of the rule |

---

### prompt/traceStep

Custom event sent at each trace step to update the UI.

```json
{
  "event": "prompt/traceStep",
  "body": {
    "index": 2,
    "kind": "execution",
    "rulesUsed": ["rule-safety", "rule-format"],
    "rulesConsidered": ["rule-safety", "rule-format", "rule-tone"],
    "explanation": "Executing with safety and format rules applied",
    "partialAnswer": "Based on your question..."
  }
}
```

**Fields:**

| Field | Type | Description |
|-------|------|-------------|
| `index` | `number` | Step index |
| `kind` | `string` | Step kind (`plan`, `execution`, `breakpoint`, `summary`) |
| `rulesUsed` | `string[]` | Rules applied in this step |
| `rulesConsidered` | `string[]` | All rules evaluated |
| `explanation` | `string?` | Step explanation |
| `partialAnswer` | `string?` | Intermediate answer |

---

### prompt/renderComplete

Custom event sent when template rendering finishes.

```json
{
  "event": "prompt/renderComplete",
  "body": {
    "variablesUsed": ["user_name", "user_role", "premium"],
    "branchesEvaluated": 2,
    "branchesTaken": 1,
    "loopsExpanded": 1,
    "warnings": []
  }
}
```

## Event Sequence Examples

### Normal Execution (no breakpoints)

```
initialized
output (category: console, "Starting execution...")
output (category: console, "[Template] Rendering...")
prompt/renderComplete
output (category: console, "[LLM] Sending to provider...")
prompt/traceStep (kind: plan)
prompt/ruleEvaluated (rule-1, applied: true)
prompt/traceStep (kind: execution)
output (category: stdout, "[LLM Response]...")
prompt/traceStep (kind: summary)
terminated
exited (exitCode: 0)
```

### Execution with Breakpoint

```
initialized
output (category: console, "Starting execution...")
prompt/renderComplete
prompt/traceStep (kind: plan)
stopped (reason: breakpoint, line: 15)
  -- client inspects variables, then sends continue --
continued
prompt/traceStep (kind: execution)
prompt/traceStep (kind: summary)
terminated
exited (exitCode: 0)
```

### Execution with Error

```
initialized
output (category: console, "Starting execution...")
output (category: stderr, "[Error] Missing variable 'user_name'")
stopped (reason: exception)
terminated
exited (exitCode: 1)
```

## Related Types

- [DAP Commands](commands.md) -- Commands that trigger these events
- [`DebugSession`](index.md#debugsession) -- Session state management
- [`ExecutionState`](index.md#executionstate) -- State enumeration
- [`PromptTrace`](../prompt_ir/prompt-trace.md) -- Trace that generates step events
- [`TraceStep`](../prompt_ir/prompt-trace.md#tracestep) -- Individual trace steps
