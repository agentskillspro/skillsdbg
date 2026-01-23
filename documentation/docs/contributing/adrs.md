---
icon: material/file-document-edit
---

# Architecture Decision Records

Architecture Decision Records (ADRs) document significant technical decisions made during the development of PromptDbg. They provide context for future contributors and serve as a historical record of design choices.

---

## What Are ADRs?

An ADR is a short document that captures a single architectural decision along with its context and consequences. ADRs are:

- **Immutable once accepted** -- If a decision is reversed, a new ADR supersedes the old one
- **Numbered sequentially** -- Each ADR gets a unique identifier (e.g., `ADR-001`)
- **Stored in version control** -- Living documentation alongside the code
- **Brief and focused** -- One decision per record, typically under one page

!!! quote "Why ADRs?"

    "Architecture decisions are the most important decisions that teams make. Yet they are often undocumented, lost in meeting notes, or buried in commit messages."
    -- Michael Nygard, *Documenting Architecture Decisions*

---

## When to Create an ADR

Create an ADR when a decision:

| Criterion | Examples |
|-----------|----------|
| **Affects multiple crates** | Changing the shared IR format, adding a new trait all providers must implement |
| **Is hard to reverse** | Choosing a serialization format, selecting a framework |
| **Has significant trade-offs** | Performance vs. simplicity, flexibility vs. type safety |
| **Will surprise future contributors** | Unconventional patterns, deliberate deviations from norms |
| **Changes existing behavior** | Modifying protocol flows, altering configuration precedence |

!!! tip "When NOT to create an ADR"

    - Routine implementation choices (which helper function to use)
    - Dependency version bumps (unless a major migration)
    - Code style preferences (covered by linting rules)
    - Bug fixes (unless they reveal a design flaw requiring architectural change)

---

## ADR Template

Store ADRs in `docs/adr/` with the filename format `ADR-NNN-short-title.md`:

```markdown
# ADR-NNN: Title of Decision

## Status

[Proposed | Accepted | Deprecated | Superseded by ADR-XXX]

## Context

What is the issue that motivates this decision? What forces are at play?
Include technical constraints, business requirements, and team context.

## Decision

What is the change that we are proposing and/or doing?
State the decision clearly and concisely.

## Consequences

What becomes easier or more difficult as a result of this decision?

### Positive

- Benefit 1
- Benefit 2

### Negative

- Trade-off 1
- Trade-off 2

### Neutral

- Observation that is neither positive nor negative
```

---

## Example ADR

!!! example "ADR-001: Use tower-lsp for LSP implementation"

    ```markdown
    # ADR-001: Use tower-lsp for LSP Implementation

    ## Status

    Accepted

    ## Context

    PromptDbg requires a Language Server Protocol (LSP) implementation to provide
    editor features (diagnostics, document symbols, semantic tokens, code lenses)
    for `.prompt.rtpl` files.

    We evaluated three options:

    1. **tower-lsp** -- A Rust LSP framework built on Tower middleware
    2. **lsp-server** -- The rust-analyzer team's minimal LSP library
    3. **Custom implementation** -- Hand-rolled JSON-RPC over stdio

    Key requirements:
    - Async request handling (provider calls may be slow)
    - Type-safe LSP message definitions
    - Middleware support for logging and metrics
    - Active maintenance and community support

    ## Decision

    Use `tower-lsp` as the LSP framework for `prompt_lsp`.

    tower-lsp provides:
    - Full LSP 3.17 type definitions via `lsp-types`
    - Built-in async runtime integration (Tokio)
    - Tower middleware compatibility for cross-cutting concerns
    - Active maintenance with regular releases

    ## Consequences

    ### Positive

    - Type-safe LSP messages reduce protocol implementation bugs
    - Async-first design matches our provider call patterns
    - Tower middleware enables clean logging and telemetry integration
    - Well-documented with examples in the ecosystem

    ### Negative

    - Adds tower ecosystem as a dependency (tower, tower-service, hyper transitively)
    - Less flexibility than a hand-rolled solution for non-standard protocol extensions
    - Requires understanding Tower's Service trait for advanced customization

    ### Neutral

    - Both tower-lsp and lsp-server are used by production language servers
    - The choice does not affect the VS Code extension implementation
    ```

---

## ADR Lifecycle

```mermaid
graph LR
    A[Proposed] --> B{Discussed in PR}
    B -->|Accepted| C[Accepted]
    B -->|Rejected| D[Rejected]
    C --> E{Needs revision?}
    E -->|Yes| F[Superseded by new ADR]
    E -->|No| G[Remains active]
```

### Status transitions

| Status | Meaning |
|--------|---------|
| **Proposed** | Under discussion, not yet decided |
| **Accepted** | Decision made and in effect |
| **Deprecated** | No longer relevant (e.g., feature removed) |
| **Superseded** | Replaced by a newer ADR (link to replacement) |

---

## Process

1. **Draft the ADR** -- Use the template above, filling in all sections
2. **Open a PR** -- Submit the ADR as a pull request for discussion
3. **Discuss** -- Team members comment on trade-offs and alternatives
4. **Accept or revise** -- Update status to "Accepted" when consensus is reached
5. **Merge** -- The ADR becomes part of the project's permanent record

!!! info "ADRs are not proposals"

    An ADR documents a decision that has been (or is being) made. For open-ended brainstorming, use GitHub Discussions instead.

---

## Existing ADRs

| ADR | Title | Status |
|-----|-------|--------|
| ADR-001 | Use tower-lsp for LSP implementation | Accepted |
| ADR-002 | Content-addressed caching for provider responses | Accepted |
| ADR-003 | SLM-based IR generation over static analysis | Accepted |
| ADR-004 | DAP over custom debug protocol | Accepted |
| ADR-005 | Workspace-level provider configuration precedence | Accepted |

---

## Further Reading

- [Documenting Architecture Decisions](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) -- Michael Nygard's original blog post
- [Architecture Overview](../architecture/overview.md) -- PromptDbg system design
- [Crate Graph](../architecture/crate-graph.md) -- How crates depend on each other
