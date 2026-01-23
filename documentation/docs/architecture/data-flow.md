# Data Flow

This page documents the primary data flows through the PromptDbg system using sequence diagrams. Each flow represents a distinct user interaction pattern.

## Editing Flow

When a user opens or edits a prompt file, the following sequence occurs:

```mermaid
sequenceDiagram
    participant Editor
    participant LSP as prompt_lsp
    participant SLM as prompt_slm
    participant IR as prompt_ir
    participant Cache as IR Cache
    participant Template as prompt_template
    participant Config as prompt_config

    Editor->>LSP: textDocument/didOpen (or didChange)
    LSP->>LSP: Compute content hash (SHA-256)
    LSP->>Cache: Lookup by hash
    alt Cache hit
        Cache-->>LSP: Cached IR nodes
    else Cache miss
        LSP->>SLM: Parse source text
        alt SLM available
            SLM->>SLM: Semantic parsing
            SLM-->>LSP: Structured parse result
        else SLM unavailable
            LSP->>LSP: Regex fallback parsing
        end
        LSP->>IR: Construct IR nodes
        IR-->>LSP: IR tree
        LSP->>Cache: Store (hash -> IR)
    end
    LSP->>Template: Resolve variables in IR
    Template->>Config: Read variable values
    Config-->>Template: Variable map
    Template-->>LSP: Expanded IR
    LSP->>LSP: Generate diagnostics
    LSP->>LSP: Compute semantic tokens
    LSP->>LSP: Compute code lenses
    LSP-->>Editor: textDocument/publishDiagnostics
    Editor->>LSP: textDocument/semanticTokens/full
    LSP-->>Editor: Semantic tokens response
```

!!! info "Incremental Updates"
    For `didChange` events, PromptDbg recomputes the content hash and checks the cache before invoking the SLM. If only whitespace or comments changed in a way that does not affect the IR, the cached version is reused.

## Debugging Flow

When a user starts a debug session to step through prompt execution:

```mermaid
sequenceDiagram
    participant Editor
    participant DAP as prompt_dap
    participant IR as prompt_ir
    participant BP as Breakpoint Manager
    participant RT as prompt_runtime
    participant Provider as LLM Provider
    participant Config as prompt_config

    Editor->>DAP: initialize
    DAP-->>Editor: capabilities
    Editor->>DAP: launch (prompt file, config)
    DAP->>Config: Load provider settings
    Config-->>DAP: Provider config
    DAP->>IR: Load IR for prompt file
    IR-->>DAP: IR tree
    DAP-->>Editor: initialized event

    Editor->>DAP: setBreakpoints (lines)
    DAP->>BP: Map lines to IR nodes
    BP-->>DAP: Verified breakpoints
    DAP-->>Editor: setBreakpoints response

    Editor->>DAP: configurationDone
    DAP->>RT: Begin execution
    RT->>RT: Walk IR tree

    loop For each IR node
        RT->>BP: Check breakpoint at node
        alt Breakpoint hit
            RT-->>DAP: Paused at node
            DAP-->>Editor: stopped event (breakpoint)
            Editor->>DAP: evaluate (expression)
            DAP->>RT: Evaluate in current context
            RT-->>DAP: Result value
            DAP-->>Editor: evaluate response
            Editor->>DAP: continue
        end
        alt Node is provider call
            RT->>Provider: HTTPS request (expanded prompt)
            Provider-->>RT: LLM response
            RT->>RT: Record trace entry
        end
    end

    RT-->>DAP: Execution complete
    DAP-->>Editor: terminated event
    Editor->>DAP: disconnect
```

### Breakpoint Mapping

Breakpoints set on source lines are mapped to IR nodes:

```mermaid
sequenceDiagram
    participant Editor
    participant DAP as prompt_dap
    participant BP as Breakpoint Manager
    participant IR as prompt_ir

    Editor->>DAP: setBreakpoints (line 5, line 12, line 20)
    DAP->>IR: Get node at line 5
    IR-->>DAP: TemplateBlock node
    DAP->>IR: Get node at line 12
    IR-->>DAP: ProviderCall node
    DAP->>IR: Get node at line 20
    IR-->>DAP: null (no mappable node)
    DAP->>BP: Register breakpoints at nodes
    BP-->>DAP: [verified, verified, unverified]
    DAP-->>Editor: setBreakpoints response
    Note over Editor: Line 20 shown as unverified<br/>(grey circle in gutter)
```

!!! warning "Unverified Breakpoints"
    Not all source lines map to IR nodes. Lines containing only comments, whitespace, or metadata directives cannot be breakpoint targets. These are reported back to the editor as unverified breakpoints.

## Stepping Flow

When the user steps through prompt execution node by node:

```mermaid
sequenceDiagram
    participant Editor
    participant DAP as prompt_dap
    participant RT as prompt_runtime
    participant Provider as LLM Provider

    Note over Editor,Provider: Session already paused at a breakpoint

    Editor->>DAP: next (step over)
    DAP->>RT: Advance to next sibling IR node
    RT->>RT: Execute current node
    alt Node is provider call
        RT->>Provider: HTTPS request
        Provider-->>RT: Response
        RT->>RT: Store in trace
    end
    RT-->>DAP: Stopped at next node
    DAP-->>Editor: stopped event (step)
    DAP-->>Editor: Variables updated

    Editor->>DAP: next (step over)
    DAP->>RT: Advance to next sibling IR node
    RT-->>DAP: Stopped at next node
    DAP-->>Editor: stopped event (step)
```

## Analysis Flow

When a user runs analysis on a completed trace (via CLI or code lens):

```mermaid
sequenceDiagram
    participant User
    participant CLI as promptdbg CLI
    participant Config as prompt_config
    participant Template as prompt_template
    participant IR as prompt_ir
    participant RT as prompt_runtime
    participant Provider as LLM Provider
    participant Trace as Trace Store

    User->>CLI: promptdbg analyze prompt.md --model gpt-4
    CLI->>Config: Load workspace config
    Config-->>CLI: Configuration
    CLI->>IR: Parse prompt file
    IR-->>CLI: IR tree
    CLI->>Template: Expand variables
    Template-->>CLI: Expanded prompt
    CLI->>RT: Execute with tracing enabled
    RT->>Provider: HTTPS request
    Provider-->>RT: LLM response
    RT->>Trace: Record full trace
    Trace-->>RT: Trace ID
    RT-->>CLI: Execution result + trace
    CLI->>CLI: Compute token counts
    CLI->>CLI: Compute latency metrics
    CLI->>CLI: Compute cost estimate
    CLI-->>User: Analysis report
```

## Cache Lifecycle

The content-addressed cache manages IR entries across the session:

```mermaid
sequenceDiagram
    participant LSP as prompt_lsp
    participant Cache as IR Cache
    participant Disk as Disk Store (optional)
    participant Eviction as Eviction Task

    Note over Cache: Cache initialized (empty)

    LSP->>Cache: Store (hash_A, IR_A)
    Cache->>Cache: Add to LRU + set TTL
    Cache->>Disk: Persist (if disk caching enabled)

    LSP->>Cache: Lookup (hash_A)
    Cache->>Cache: Update LRU position
    Cache-->>LSP: IR_A (hit)

    LSP->>Cache: Store (hash_B, IR_B)
    LSP->>Cache: Store (hash_C, IR_C)

    Note over Eviction: Background task runs periodically

    Eviction->>Cache: Check TTL expiry
    Cache->>Cache: Remove expired entries
    Cache->>Disk: Remove from disk

    Eviction->>Cache: Check LRU capacity
    alt Over capacity
        Cache->>Cache: Evict least-recently-used
        Cache->>Disk: Remove from disk
    end
```

## Error Recovery Flow

When errors occur at various stages of the pipeline:

```mermaid
sequenceDiagram
    participant Editor
    participant LSP as prompt_lsp
    participant SLM as prompt_slm
    participant RT as prompt_runtime
    participant Provider as LLM Provider

    Note over Editor,Provider: SLM connection failure during edit

    Editor->>LSP: textDocument/didChange
    LSP->>SLM: Parse request
    SLM--xLSP: Connection error
    LSP->>LSP: Fall back to regex parsing
    LSP->>LSP: Generate degraded IR
    LSP-->>Editor: Diagnostics (with info: "SLM unavailable")

    Note over Editor,Provider: Provider timeout during debug

    Editor->>LSP: Code lens: "Run prompt"
    LSP->>RT: Execute prompt
    RT->>Provider: HTTPS request
    Provider--xRT: Timeout (30s)
    RT-->>LSP: ProviderTimeoutError
    LSP-->>Editor: Diagnostic hint
    Note over Editor: "Provider timed out.<br/>Check network or increase timeout<br/>in promptdbg.toml"
```

!!! tip "Trace Inspection"
    All provider interactions are recorded in the trace, including failed attempts. This allows post-mortem analysis of timeout patterns and rate limit behavior through the analysis flow.
