---
icon: material/format-paint
---

# Code Style

Consistent code style makes the codebase easier to read, review, and maintain. This page covers formatting, linting, and commit message conventions for both Rust and TypeScript.

---

## Rust

### Formatting

All Rust code must be formatted with `rustfmt` using the project's default configuration:

```bash
# Format all code
cargo fmt

# Check formatting without modifying files
cargo fmt --check
```

### Linting

We run `clippy` with denied warnings -- all clippy lints must pass cleanly:

```bash
cargo clippy -- -D warnings
```

!!! failure "CI enforcement"

    Pull requests that fail `cargo fmt --check` or `cargo clippy -- -D warnings` will not pass CI and cannot be merged.

### Rust Guidelines

| Guideline | Rationale |
|-----------|-----------|
| Use `Result<T, E>` for fallible operations | Panics crash the daemon; errors should be recoverable |
| Define errors with `thiserror` | Consistent, derivable error types with context |
| Document public APIs with `///` doc comments | Enables `cargo doc` and IDE hover information |
| Keep functions under 50 lines | Smaller functions are easier to test and review |
| Use meaningful variable names | No single-letter names except in iterators (`i`, `x`) |
| Prefer `impl Trait` in argument position | More flexible than concrete types for callers |

### Example: Error handling

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TemplateError {
    #[error("missing variable: {0}")]
    MissingVariable(String),

    #[error("syntax error at line {line}: {message}")]
    SyntaxError { line: usize, message: String },

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub fn render(template: &str, ctx: &Context) -> Result<String, TemplateError> {
    // Return errors, never panic
    let parsed = parse(template)?;
    evaluate(&parsed, ctx)
}
```

### Example: Doc comments

```rust
/// Renders a template string with the given context variables.
///
/// # Arguments
///
/// * `template` - The raw template string containing `{{ variable }}` placeholders
/// * `ctx` - A context map of variable names to their values
///
/// # Errors
///
/// Returns [`TemplateError::MissingVariable`] if the template references
/// a variable not present in the context.
///
/// # Examples
///
/// ```
/// let result = render("Hello {{ name }}", &json!({"name": "World"}));
/// assert_eq!(result.unwrap(), "Hello World");
/// ```
pub fn render(template: &str, ctx: &Context) -> Result<String, TemplateError> {
    // ...
}
```

---

## TypeScript (VS Code Extension)

### Formatting and Linting

```bash
cd vscode-promptdbg

# Run linter
npm run lint

# Format code
npm run format
```

### TypeScript Guidelines

| Guideline | Rationale |
|-----------|-----------|
| Enable **strict mode** | Catches type errors at compile time |
| Prefer `async/await` over callbacks | Cleaner control flow, better error handling |
| Document exported functions with **JSDoc** | IDE support and generated documentation |
| Use `readonly` where appropriate | Prevents accidental mutation |
| Prefer `interface` over `type` for object shapes | Better error messages, extensibility |

### Example: Async function with JSDoc

```typescript
/**
 * Activates the PromptDbg extension and starts the language server.
 *
 * @param context - The VS Code extension context
 * @returns A promise that resolves when the server is ready
 * @throws If the server binary cannot be found
 */
export async function activate(
  context: vscode.ExtensionContext
): Promise<void> {
  const serverPath = getServerPath(context);
  const client = await startLanguageServer(serverPath);
  context.subscriptions.push(client);
}
```

---

## Commit Messages

We follow [Conventional Commits](https://www.conventionalcommits.org/) for all commit messages. This enables automated changelog generation and semantic versioning.

### Format

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

### Types

| Type | When to use |
|------|-------------|
| `feat` | A new feature |
| `fix` | A bug fix |
| `docs` | Documentation-only changes |
| `refactor` | Code change that neither fixes a bug nor adds a feature |
| `test` | Adding or updating tests |
| `chore` | Build process, CI, dependencies, tooling |

### Scopes

Use the crate or component name as the scope:

- `lsp`, `dap`, `runtime`, `template`, `slm`, `config`, `ir`
- `vscode` for extension changes
- `docs` for documentation changes
- `ci` for CI/CD changes

### Examples

```
feat(lsp): add semantic tokens for template syntax
fix(runtime): handle provider timeout correctly
docs(readme): add quick start section
refactor(template): extract parser into separate module
test(dap): add breakpoint verification tests
chore(deps): update tower-lsp to 0.20
```

### Multi-line commit body

For complex changes, include a body explaining the **why**:

```
fix(runtime): handle provider timeout correctly

The previous implementation did not respect the configured timeout
for streaming responses, causing the runtime to hang indefinitely
when a provider became unresponsive.

Fixes #142
```

!!! tip "Commit message validation"

    Consider installing [commitlint](https://commitlint.js.org/) locally to validate messages before pushing:

    ```bash
    npm install -g @commitlint/cli @commitlint/config-conventional
    echo "module.exports = {extends: ['@commitlint/config-conventional']}" > commitlint.config.js
    ```
