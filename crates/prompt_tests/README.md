# prompt_tests

> Integration and regression test suite for the **[PromptDbg](https://github.com/skelf-research/lmdbg)** workspace. Internal — not published to crates.io.

This crate hosts cross-crate regression tests that don't belong in any single library crate's `#[cfg(test)]` module:

- **`ir_stability`** — snapshots the `PromptIR` for representative `.prompt.rtpl` fixtures so unintended IR changes are caught before release.
- **`runtime_trace`** — exercises the full template-render → IR-build → runtime-execute pipeline and asserts trace shape.
- **`template_regression`** — replay-style tests for the templating engine across the corpus in `examples/` and `templates/`.

If you're a contributor, run them with:

```bash
cargo test -p prompt_tests
```

If you're a user evaluating PromptDbg, the public surface lives in the workspace's other crates:

- **[`promptdbg`](https://crates.io/crates/promptdbg)** — the CLI.
- [`prompt_ir`](https://crates.io/crates/prompt_ir), [`prompt_template`](https://crates.io/crates/prompt_template), [`prompt_slm`](https://crates.io/crates/prompt_slm), [`prompt_runtime`](https://crates.io/crates/prompt_runtime), [`prompt_lsp`](https://crates.io/crates/prompt_lsp), [`prompt_dap`](https://crates.io/crates/prompt_dap), [`prompt_config`](https://crates.io/crates/prompt_config).

## License

[MIT](https://github.com/skelf-research/lmdbg/blob/main/LICENSE) © PromptDbg Contributors.
