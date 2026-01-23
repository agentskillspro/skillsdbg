# Changelog

All notable changes to PromptDbg will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2025-12-25

### Added

- Initial release of PromptDbg
- Template engine with variable interpolation, conditionals, and loops
- LLM-powered IR generation via `prompt_slm`
- Language Server Protocol (LSP) with document symbols, semantic tokens, diagnostics, and code lenses
- Debug Adapter Protocol (DAP) with breakpoints, stepping, and trace collection
- CLI commands: `run`, `debug`, `analyze`, `render`, `test`, `breakpoints`, `fix`, `config`, `lsp`, `dap`
- Provider support: OpenAI, Anthropic, Custom HTTP, Local
- Content-addressed caching with LRU eviction
- Telemetry and metrics collection
- VS Code extension with syntax highlighting and debugging support
- Zero-config provider auto-detection from environment variables
- Lint diagnostics for conflicts, unreachable code, malformed annotations, style, and safety issues
- Automated test generation (positive, negative, edge cases)
- Breakpoint suggestions with confidence scoring
- Lint auto-fix suggestions
