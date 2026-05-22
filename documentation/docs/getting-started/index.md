---
icon: material/rocket-launch
description: Install PromptDbg, set up your LLM provider, and debug your first .prompt.rtpl file in under five minutes — VS Code or CLI.
---

# Getting Started

Get up and running with PromptDbg in minutes. This section walks you through everything you need to go from zero to debugging your first LLM prompt.

---

## What You Will Learn

<div class="grid cards" markdown>

-   :material-download-circle:{ .lg .middle } **Installation**

    ---

    Install PromptDbg from source, configure your PATH, and set up the VS Code extension.

    [:octicons-arrow-right-24: Installation](installation.md)

-   :material-file-code:{ .lg .middle } **Your First Prompt**

    ---

    Create a `.prompt.rtpl` file, add rules and breakpoints, and run your first debug session.

    [:octicons-arrow-right-24: First Prompt](first-prompt.md)

-   :material-console:{ .lg .middle } **CLI Quick Reference**

    ---

    A concise reference card of all CLI commands, flags, and usage patterns.

    [:octicons-arrow-right-24: CLI Quick Reference](cli-quickref.md)

-   :material-cog:{ .lg .middle } **Configuration**

    ---

    Configure providers, analysis engines, and per-file settings via TOML, env vars, or annotations.

    [:octicons-arrow-right-24: Configuration](configuration.md)

-   :material-lifebuoy:{ .lg .middle } **Troubleshooting**

    ---

    Solutions for common issues including daemon startup, authentication, and template errors.

    [:octicons-arrow-right-24: Troubleshooting](troubleshooting.md)

</div>

---

## Recommended Path

!!! tip "New to PromptDbg?"

    Follow these pages in order for the smoothest onboarding experience:

    1. **Installation** -- get the toolchain on your machine
    2. **Your First Prompt** -- write and debug a template
    3. **Configuration** -- fine-tune provider and analysis settings
    4. **CLI Quick Reference** -- learn the full command surface

    After completing the Getting Started section, continue to the [User Guide](../guide/index.md) for deep dives into templates, debugging workflows, and provider integrations.

## Prerequisites at a Glance

| Requirement | Minimum Version | Purpose |
|-------------|----------------|---------|
| Rust toolchain | 1.70+ | Building from source |
| VS Code | 1.80+ | Editor integration (optional) |
| LLM provider access | -- | OpenAI, Anthropic, or local model |
