# System Overview

This page provides a high-level view of the PromptDbg architecture, showing how the major components relate to each other and what responsibilities each module carries.

## Component Diagram

```mermaid
graph TB
    subgraph Editor["Editor (VS Code / Any LSP Client)"]
        E_LSP["LSP Client"]
        E_DAP["DAP Client"]
        E_UI["Editor UI"]
    end

    subgraph PromptDbg["PromptDbg Server Process"]
        subgraph LSP["prompt_lsp"]
            LSP_SRV["LSP Server<br/>(tower-lsp)"]
            DOC_SYNC["Document Sync"]
            SYMBOLS["Symbol Provider"]
            TOKENS["Semantic Tokens"]
            LENSES["Code Lenses"]
            DIAG["Diagnostics"]
        end

        subgraph DAP["prompt_dap"]
            DAP_SRV["DAP Server"]
            BP["Breakpoint Manager"]
            STEP["Step Controller"]
            EVAL["Expression Evaluator"]
        end

        subgraph Core["Core Pipeline"]
            CONFIG["prompt_config"]
            TMPL["prompt_template"]
            SLM["prompt_slm"]
            IR["prompt_ir"]
            CACHE["IR Cache<br/>(SHA-256 / LRU)"]
            RT["prompt_runtime"]
        end

        subgraph CLI_MOD["promptdbg"]
            CLI["CLI Interface<br/>(clap)"]
        end
    end

    subgraph External["External Services"]
        LLM["LLM Providers<br/>(OpenAI, Anthropic, Azure)"]
        SLM_SVC["SLM Service<br/>(Local / Remote)"]
    end

    E_LSP <-->|"JSON-RPC"| LSP_SRV
    E_DAP <-->|"DAP Protocol"| DAP_SRV

    LSP_SRV --> DOC_SYNC
    LSP_SRV --> SYMBOLS
    LSP_SRV --> TOKENS
    LSP_SRV --> LENSES
    LSP_SRV --> DIAG

    DOC_SYNC --> SLM
    SLM --> IR
    IR --> CACHE
    TMPL --> IR
    CONFIG --> RT
    CONFIG --> SLM

    DAP_SRV --> BP
    DAP_SRV --> STEP
    DAP_SRV --> EVAL
    BP --> IR
    STEP --> RT

    RT -->|"HTTPS"| LLM
    SLM -->|"HTTPS"| SLM_SVC
    CLI --> CONFIG
    CLI --> RT
```

## Module Responsibilities

Each module in the system has a clearly defined responsibility boundary:

### Protocol Layers

| Module | Responsibility |
|--------|---------------|
| `prompt_lsp` | Implements the Language Server Protocol. Handles document synchronization, provides symbols, semantic tokens, code lenses, and diagnostics to the editor. |
| `prompt_dap` | Implements the Debug Adapter Protocol. Manages breakpoints, stepping through prompt execution, and delivering trace data back to the editor. |
| `promptdbg` | CLI entry point. Parses command-line arguments and dispatches to the appropriate subsystem (LSP server, DAP server, or direct execution). |

### Core Pipeline

| Module | Responsibility |
|--------|---------------|
| `prompt_ir` | Defines the Intermediate Representation for parsed prompts. Provides the canonical data structure that all other modules operate on. |
| `prompt_config` | Loads, validates, and provides access to workspace configuration (provider settings, model parameters, template paths). |
| `prompt_template` | Expands template syntax (variables, conditionals, loops) into concrete prompt text. Operates on IR nodes. |
| `prompt_slm` | Communicates with a Small Language Model to perform semantic parsing -- understanding prompt structure beyond what regex can detect. |
| `prompt_runtime` | Executes prompt calls against configured LLM providers. Manages HTTP connections, retries, and trace collection. |

### Testing

| Module | Responsibility |
|--------|---------------|
| `prompt_tests` | Integration tests that exercise the full pipeline from source text through to provider responses using mock services. |

## Component Interactions

The components interact through well-defined interfaces:

### Editor-to-Server Communication

All communication between the editor and PromptDbg uses standard protocols over JSON-RPC (LSP) or the DAP wire format. The server maintains a single process that hosts both protocol handlers concurrently via Tokio.

!!! note "Single Process Architecture"
    Both the LSP and DAP servers run within the same OS process, sharing the IR cache and configuration state. This avoids inter-process synchronization overhead and ensures consistent views of the prompt workspace.

### Core Pipeline Flow

The core pipeline processes prompt documents through a series of transformations:

1. **Source text** arrives via `didOpen` or `didChange` notifications.
2. **SLM compilation** (or regex fallback) produces IR nodes.
3. **IR nodes** are cached using content-addressed hashing.
4. **Template expansion** resolves variables against the current configuration.
5. **Runtime execution** sends expanded prompts to LLM providers.
6. **Traces** are collected and delivered to the DAP client or CLI output.

### Async Architecture

```mermaid
graph LR
    subgraph Tokio["Tokio Runtime"]
        T1["LSP Task"]
        T2["DAP Task"]
        T3["SLM Request"]
        T4["Provider Request"]
        T5["Cache Eviction"]
    end

    T1 -->|"spawn"| T3
    T2 -->|"spawn"| T4
    T5 -->|"background"| T5
```

All I/O-bound operations (SLM requests, provider calls, file system access) are executed as Tokio tasks. This ensures the LSP and DAP handlers remain responsive even when provider calls take seconds to complete.

## Process Lifecycle

```mermaid
graph TD
    START["Editor launches PromptDbg"] --> INIT["Initialize LSP + DAP"]
    INIT --> READY["Server ready"]
    READY --> EDIT["Handle edits<br/>(didOpen/didChange)"]
    READY --> DEBUG["Handle debug<br/>(launch/step)"]
    READY --> IDLE["Idle<br/>(cache eviction)"]
    EDIT --> READY
    DEBUG --> READY
    IDLE --> READY
    READY --> SHUT["Shutdown<br/>(editor closes)"]
```

The server process is long-lived, starting when the editor opens a prompt workspace and shutting down when the editor closes. Between requests, background tasks handle cache eviction (LRU + TTL) and log flushing.
