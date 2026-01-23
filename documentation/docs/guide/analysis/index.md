# Analysis Overview

PromptDbg integrates a Small Language Model (SLM) to provide real-time, intelligent analysis of your prompt templates. The analysis engine powers editor features such as diagnostics, code actions, and smart suggestions -- transforming prompt development from guesswork into a structured engineering workflow.

## What Does the SLM Do?

The analysis SLM examines your `.prompt.rtpl` files and produces structured insights without executing the prompt against a production LLM. It operates entirely on the template source and its intermediate representation (IR), providing:

- **IR Generation** -- Compiles your template into a structured `PromptIR` graph of typed nodes.
- **Linting** -- Detects conflicts, unreachable sections, malformed syntax, style issues, and safety concerns.
- **Auto-fixes** -- Suggests concrete text edits to resolve diagnostics automatically.
- **Test Generation** -- Creates test cases (positive, negative, edge) for specific IR nodes.
- **Breakpoint Suggestions** -- Recommends where to place breakpoints based on structural complexity and risk.

!!! info "Local-First Analysis"
    The analysis SLM runs locally or against your configured provider. No prompt content is sent to third-party services unless you explicitly configure an external provider.

## The AnalysisProvider Trait

All analysis capabilities are defined by the `AnalysisProvider` trait:

```rust
pub trait AnalysisProvider {
    async fn generate_ir(&self, source: &str) -> Result<PromptIR>;
    async fn lint(&self, ir: &PromptIR) -> Result<Vec<Diagnostic>>;
    async fn suggest_breakpoints(&self, ir: &PromptIR) -> Result<Vec<SuggestedBreakpoint>>;
    async fn generate_tests(&self, ir: &PromptIR, node_id: &str) -> Result<Vec<GeneratedTestCase>>;
    async fn suggest_fixes(&self, ir: &PromptIR, diagnostic: &Diagnostic) -> Result<Vec<SuggestedFix>>;
}
```

Each method takes the template source or its IR and returns structured, typed results that editor tooling can consume directly.

## How Analysis Powers Editor Features

The analysis pipeline connects to your editor through the Language Server Protocol (LSP):

```mermaid
graph LR
    A[.prompt.rtpl] --> B[AnalysisClient]
    B --> C[generate_ir]
    C --> D[PromptIR]
    D --> E[lint]
    D --> F[suggest_breakpoints]
    D --> G[generate_tests]
    E --> H[Diagnostics Panel]
    E --> I[suggest_fixes]
    I --> J[Code Actions]
    F --> K[Gutter Suggestions]
    G --> L[Test Explorer]
```

| Editor Feature | Analysis Method | Result |
|---------------|----------------|--------|
| Squiggly underlines | `lint` | Diagnostics with severity and location |
| Quick Fix menu | `suggest_fixes` | Code actions with text edits |
| Suggested breakpoints | `suggest_breakpoints` | Gutter icons with confidence |
| Test lens | `generate_tests` | Runnable test cases |
| IR Explorer view | `generate_ir` | Navigable node tree |

## The AnalysisClient

The default implementation, `AnalysisClient`, communicates with the configured SLM provider over HTTP:

```rust
let client = AnalysisClient::new(provider_config);
let ir = client.generate_ir(&template_source).await?;
let diagnostics = client.lint(&ir).await?;
```

!!! tip "Caching for Responsiveness"
    Analysis results are cached using content-addressed hashing. If your template has not changed, subsequent analysis calls return instantly from cache. See [Caching](../caching/index.md) for details.

## Analysis Lifecycle

A typical analysis cycle follows these steps:

1. **File saved** -- The editor detects a change to a `.prompt.rtpl` file.
2. **IR generated** -- `generate_ir` produces a fresh `PromptIR` (or returns from cache).
3. **Lint pass** -- `lint` runs over the IR, producing diagnostics.
4. **Fixes computed** -- For each diagnostic, `suggest_fixes` provides actionable repairs.
5. **Suggestions updated** -- Breakpoint suggestions and test cases are refreshed in the background.

!!! warning "Analysis Requires a Provider"
    The analysis engine needs a configured SLM provider to function. If no provider is configured, analysis features will be unavailable. See [Providers](../providers/index.md) for setup instructions.

## Next Steps

<div class="grid cards" markdown>

-   :material-file-tree: [**IR Generation**](ir-generation.md)

    How the SLM compiles templates into PromptIR nodes

-   :material-alert-circle: [**Lint Rules**](lint-rules.md)

    Full catalog of diagnostic codes and categories

-   :material-wrench: [**Auto-fixes**](autofixes.md)

    Applying suggested fixes via CLI and editor

-   :material-test-tube: [**Test Generation**](test-generation.md)

    Generating and running tests for prompt nodes

-   :material-map-marker-plus: [**Breakpoint Suggestions**](breakpoint-suggestions.md)

    AI-driven breakpoint placement with confidence scores

</div>
