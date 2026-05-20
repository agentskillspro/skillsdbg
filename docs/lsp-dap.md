# LSP and Debug Protocol

> **Deeper reference:** see the protocol-specific pages on the MkDocs site — [LSP Protocol](../documentation/docs/architecture/lsp-protocol.md) and [DAP Protocol](../documentation/docs/architecture/dap-protocol.md) — for the full message schema and lifecycle. This file is the quick in-repo snapshot.

PromptDbg exposes a rich set of editor integrations via LSP extensions and a Debug Adapter Protocol (DAP) endpoint. This document captures the behaviors clients should expect and illustrates how each capability translates into developer-facing value: structured editing, instant diagnostics, and reproducible debugging sessions.

## LSP lifecycle
1. **Initialization**
   - `initialize` advertises support for document symbols, semantic tokens, diagnostics, and custom `prompt/*` requests.
2. **Document sync**
   - `textDocument/didOpen` and `didChange` trigger SLM IR generation with debounce.
   - The resulting IR is cached alongside the `textDocument` version; stale IR is rejected when a debug request arrives with mismatched versions.
3. **Symbols and structure**
   - `textDocument/documentSymbol` maps IR nodes to standard `SymbolKind` values:
     - `Rule` → `Method`
     - `Condition` → `Event`
     - `Breakpoint` → `Boolean`
     - `Section` → `Namespace`
4. **Semantic tokens**
   - Template delimiters (`{% %}`, `{{ }}`) map to `keyword` and `macro`.
   - IR annotations (`// @rule ...`) are tagged as `comment` with modifier `documentation`.
5. **Code lenses**
   - Above each rule node: `Run tests` (invokes generated tests) and `Toggle breakpoint`.
   - Above each condition node: `Generate tests`.
   - At the document level: `Debug prompt…` entry point.
6. **Diagnostics**
   - Template parser errors flow directly to `publishDiagnostics`.
   - SLM `lint` diagnostics cover conflicting instructions, unreachable conditions, malformed annotations, and missing provider configuration hints.

## Custom LSP methods
- `prompt/getIr` – Return the cached `PromptIR` for tooling that wants direct access.
- `prompt/listTests` – Fetch generated tests grouped by rule/condition.
- `prompt/startDebug` – Convenience method for clients that do not implement the full DAP; accepts prompt URI, provider overrides, template context, and test input.

## Debug Adapter configuration

**Zero-config:** Just press F5. PromptDbg auto-detects providers from environment variables (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, etc.).

For custom configurations, use standard VS Code-style launch configs:
```jsonc
{
  "type": "promptdbg",
  "request": "launch",
  "name": "Debug Prompt",
  "program": "${file}",
  // All fields below are OPTIONAL - auto-detected if omitted
  "provider": "openai",
  "model": "gpt-4",
  "envApiKey": "OPENAI_API_KEY",
  "input": "User test message here...",
  "templateContext": {
    "user_is_expert": false,
    "config": { "tone": "casual" }
  }
}
```

**Minimal config:** Only `program` is required. Provider/model auto-detected from environment.

## Breakpoint handling
1. Client sets breakpoints by line/column via `setBreakpoints`.
2. Server cross-references the current IR to find nodes covering the requested range.
3. If the IR node is `IRKind::Breakpoint`, the breakpoint is bound directly to that node ID; otherwise a soft breakpoint is created on the enclosing rule/condition.
4. The runtime reports breakpoint hits by node ID. When a match occurs, the DAP sends a `stopped` event with the source range from the IR.
5. Breakpoints tied to missing/changed nodes are reported as `verified:false` until the IR refreshes.

## Execution controls
- `launch` – Validates provider config, template context, and IR availability. Supports `noDebug` for run-without-breakpoints.
- `continue` – Resumes execution after a breakpoint hit by issuing the next runtime step.
- `next` – Requests the runtime to advance to the next IR node transition (plan step, condition evaluation, or rule application).
- `evaluate` – Allows ad-hoc test input or context changes mid-session; the runtime restarts execution with the updated parameters.

## Trace delivery
- Each runtime step emits a `PromptTrace` fragment through DAP events or responses.
- Steps include `kind` (`Plan`, `Execution`, `Breakpoint`, `Summary`), timestamps, textual explanations, partial answers, and lists of rule/condition/breakpoint IDs.
- Clients should accumulate these steps to render timelines, rule hit counts, and final outputs.

## Error handling
- Missing provider configuration → `launch` responds with a structured error explaining the required fields and available configuration locations.
- Stale IR → server requests that the client save or re-open the file to refresh; debug launch is aborted rather than running with mismatched ranges.
- Template evaluation failure → server returns diagnostics and a DAP `terminated` event without contacting the provider.
- Provider or network errors → server includes HTTP status, response body (when safe), and hints for retries while preserving the collected trace up to the failure point.

## See also

- [Getting Started](getting-started.md) – Quick setup and first debug session
- [Architecture Guide](architecture.md) – How LSP and DAP fit in the system
- [Data Models](data-models.md) – `PromptIR` and `PromptTrace` definitions
- [Provider Configuration](providers.md) – Provider setup and auto-detection
