# skillsdbg_tests

> Integration and regression test suite for the **[skillsdbg](https://github.com/agentskillspro/skillsdbg)** workspace. Internal — not published to crates.io.

This crate hosts cross-crate regression tests that don't belong in any single library crate's `#[cfg(test)]` module:

- **`ir_stability`** — snapshots the `PromptIR` for representative `.prompt.rtpl` fixtures so unintended IR changes are caught before release.
- **`runtime_trace`** — exercises the full template-render → IR-build → runtime-execute pipeline and asserts trace shape.
- **`template_regression`** — replay-style tests for the templating engine across the corpus in `examples/` and `templates/`.

If you're a contributor, run them with:

```bash
cargo test -p skillsdbg_tests
```

If you're a user evaluating skillsdbg, the public surface lives in the workspace's other crates:

- **[`skillsdbg`](https://crates.io/crates/skillsdbg)** — the CLI.
- [`skillsdbg_ir`](https://crates.io/crates/skillsdbg_ir), [`skillsdbg_template`](https://crates.io/crates/skillsdbg_template), [`skillsdbg_slm`](https://crates.io/crates/skillsdbg_slm), [`skillsdbg_runtime`](https://crates.io/crates/skillsdbg_runtime), [`skillsdbg_lsp`](https://crates.io/crates/skillsdbg_lsp), [`skillsdbg_dap`](https://crates.io/crates/skillsdbg_dap), [`skillsdbg_config`](https://crates.io/crates/skillsdbg_config).

## License

[MIT](https://github.com/agentskillspro/skillsdbg/blob/main/LICENSE) © skillsdbg Contributors.
