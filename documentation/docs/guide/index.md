---
description: Deep dives on the PromptDbg toolkit — template syntax, debugging modes, providers, lint rules, response caching, telemetry, and best practices for LLM prompt engineering.
---

# User Guide

The PromptDbg User Guide covers everything you need to effectively debug, analyze, and optimize your LLM-powered applications. Each section focuses on a core capability of the toolkit.

## Sections

<div class="grid cards" markdown>

-   :material-file-document-outline: **[Templates](templates/index.md)**

    ---

    Define reusable prompt templates with typed variables, version tracking, and composition patterns.

-   :material-bug: **[Debugging](debugging/index.md)**

    ---

    Set breakpoints on prompt calls, inspect request/response payloads, and step through chain executions.

-   :material-cloud-outline: **[Providers](providers/index.md)**

    ---

    Configure LLM providers including OpenAI, Anthropic, custom HTTP endpoints, and local models.

-   :material-chart-bar: **[Analysis](analysis/index.md)**

    ---

    Generate intermediate representations, run linting rules, and analyze prompt quality metrics.

-   :material-cached: **[Caching](caching/index.md)**

    ---

    Cache LLM responses for faster iteration during development and reproducible test runs.

-   :material-chart-timeline-variant: **[Telemetry](telemetry/index.md)**

    ---

    Collect latency, token usage, and cost metrics across all provider calls.

</div>

## Quick Navigation

| Section | Description | Key Topics |
|---------|-------------|------------|
| [Templates](templates/index.md) | Prompt template system | Variables, composition, versioning |
| [Debugging](debugging/index.md) | Interactive debugging | Breakpoints, stepping, inspection |
| [Providers](providers/index.md) | LLM provider config | OpenAI, Anthropic, local models |
| [Analysis](analysis/index.md) | Prompt analysis tools | IR generation, linting, metrics |
| [Caching](caching/index.md) | Response caching | Dev cache, replay, invalidation |
| [Telemetry](telemetry/index.md) | Observability | Latency, tokens, cost tracking |

## Getting Started

If you are new to PromptDbg, we recommend starting with the [Getting Started](../getting-started/index.md) guide first, then exploring the sections above in order. For provider setup specifically, most users can rely on zero-config auto-detection -- just set your API key as an environment variable and PromptDbg handles the rest.

!!! tip "Zero-Config Providers"

    PromptDbg automatically detects your LLM provider from environment variables. If you have `OPENAI_API_KEY` or `ANTHROPIC_API_KEY` set, no additional configuration is needed.
