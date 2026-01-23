# Debugging Prompts with PromptDbg

Debugging prompts has traditionally been a guessing game: change a word, re-run, hope for the best. PromptDbg brings the same structured debugging experience you expect from code editors to the world of prompt engineering.

## What Does Debugging Mean for Prompts?

When you debug traditional code, you pause execution, inspect variables, and step through logic. Prompt debugging applies the same principles to template rendering and LLM execution:

- **Pause** at specific points in your template to inspect what has been rendered so far.
- **Inspect** the variables, branches, and context that shape your final prompt.
- **Step** through the intermediate representation (IR) nodes that PromptDbg compiles your template into.
- **Trace** the full execution path, including which rules were applied and what the LLM returned.

!!! info "Prompts Are Programs"
    A prompt template with conditionals, loops, and variable interpolation is effectively a program. PromptDbg treats it as one, giving you the tools to understand its behavior deterministically.

## Comparison with Traditional Debugging

| Concept | Code Debugging | Prompt Debugging |
|---------|---------------|-----------------|
| **Pause execution** | Breakpoint on a line | Breakpoint on a template line or IR node |
| **Inspect state** | Variable watch panel | Template variables, rendered output, context |
| **Step through** | Step over/into functions | Step through IR node transitions |
| **Trace execution** | Call stack / profiler | TraceStep timeline (Plan, Execution, Summary) |
| **Conditional stop** | Conditional breakpoints | Condition expressions on breakpoints |
| **Dry run** | Unit test with mocks | Template-only mode (no LLM calls) |

## Debugging Modes

PromptDbg provides two primary modes, each suited to a different stage of development:

=== "Template-Only Mode"

    Renders your template without making any LLM calls. Use this to verify variable interpolation, branch logic, and output structure before spending tokens.

=== "Full Debug Mode"

    Executes the complete pipeline: template rendering, IR compilation, and LLM execution. Provides full traces, breakpoint hits, and response inspection.

## Capabilities at a Glance

- **Breakpoints** -- annotation-based, gutter-click, or AI-suggested with confidence scores
- **Stepping controls** -- continue, next, and evaluate for interactive exploration
- **Trace timeline** -- a step-by-step record of plan, execution, and summary phases
- **Variable inspection** -- see every variable access, branch decision, and partial render
- **Export and replay** -- save traces for regression testing and team review

## Next Steps

<div class="grid cards" markdown>

-   :material-swap-horizontal: [**Debug Modes**](modes.md)

    Understand template-only, full, and dry-run modes

-   :material-debug-step-over: [**Breakpoints**](breakpoints.md)

    Set annotation, gutter, and AI-suggested breakpoints

-   :material-skip-next: [**Stepping & Controls**](stepping.md)

    Navigate execution with continue, next, and evaluate

-   :material-chart-timeline: [**Trace Timeline**](traces.md)

    Read and export the full execution trace

-   :material-variable: [**Variable Inspection**](variables.md)

    Inspect template variables, branches, and rendered output

</div>
