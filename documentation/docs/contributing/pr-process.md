---
icon: material/source-pull
---

# Pull Request Process

This page describes how to prepare, submit, and manage pull requests for PromptDbg.

---

## Before Submitting

Follow these steps before opening a pull request:

### 1. Create an issue

!!! important "Discuss first"

    For significant changes, open an issue to discuss the approach before investing time in implementation. Small fixes (typos, minor bugs) can go straight to a PR.

### 2. Fork and branch

```bash
# Fork the repository on GitHub, then clone your fork
git clone https://github.com/YOUR_USERNAME/promptdbg.git
cd promptdbg

# Create a feature branch from main
git checkout -b feat/your-feature-name main
```

!!! tip "Branch naming"

    Use the conventional commit type as a prefix:

    - `feat/add-streaming-traces`
    - `fix/timeout-handling`
    - `docs/update-provider-guide`
    - `refactor/extract-parser-module`

### 3. Write tests

Add or update tests for your changes. See the [Testing](testing.md) guide for patterns and expectations.

### 4. Update documentation

If your change affects user-facing behavior:

- Update relevant documentation pages
- Add or update code examples
- Update CLI help text if applicable

### 5. Run all checks

```bash
# Format check
cargo fmt --check

# Lint check
cargo clippy -- -D warnings

# Run all tests
cargo test

# For VS Code extension changes
cd vscode-promptdbg && npm run lint && npm test
```

!!! failure "All checks must pass"

    CI will reject PRs that fail any of the above checks. Run them locally before pushing to save time.

---

## PR Checklist

Before marking your PR as ready for review, verify:

- [x] Code follows project [style guidelines](code-style.md)
- [x] Tests added or updated for all changes
- [x] Documentation updated if behavior changed
- [x] Commit messages follow [Conventional Commits](code-style.md#commit-messages)
- [x] All CI checks pass
- [x] PR description explains the **why**, not just the **what**
- [x] Related issue linked (if applicable)

---

## PR Template

When you open a pull request, use this structure for the description:

```markdown
## Summary

Brief description of what this PR does and why.

## Changes

- Change 1: description
- Change 2: description
- Change 3: description

## Testing

How was this tested? Include:
- New test names added
- Manual testing steps performed
- Edge cases considered

## Related Issues

Fixes #123
Related to #456

## Screenshots (if applicable)

Add screenshots for UI/extension changes.
```

!!! example "Good PR description"

    ```markdown
    ## Summary

    Adds timeout handling for streaming provider responses. Previously,
    the runtime would hang indefinitely if a provider stopped sending
    chunks mid-stream.

    ## Changes

    - Added configurable `stream_timeout` to ProviderConfig
    - Implemented timeout detection in the streaming response handler
    - Added RuntimeError::StreamTimeout variant with context

    ## Testing

    - Added `test_provider_stream_timeout_returns_error`
    - Added `test_provider_stream_timeout_respects_config`
    - Manually tested with a mock server that delays chunks

    ## Related Issues

    Fixes #142
    ```

---

## Review Process

```mermaid
graph TD
    A[Submit PR] --> B[CI runs automatically]
    B --> C{CI passes?}
    C -->|No| D[Fix issues, push updates]
    D --> B
    C -->|Yes| E[Maintainer reviews]
    E --> F{Approved?}
    F -->|Changes requested| G[Address feedback]
    G --> B
    F -->|Yes| H[Maintainer merges]
    H --> I[Delete feature branch]
```

### What to expect

1. **CI runs automatically** -- Tests, formatting, and linting are checked on every push
2. **Maintainer reviews** -- A project maintainer will review your code within a few business days
3. **Feedback cycle** -- Address review comments with additional commits (do not force-push during review)
4. **Approval and merge** -- Once approved, a maintainer will merge using squash-and-merge

### Review criteria

Reviewers evaluate PRs against these criteria:

| Criterion | What reviewers check |
|-----------|---------------------|
| **Correctness** | Does the code do what it claims? Are edge cases handled? |
| **Tests** | Are changes adequately tested? Do tests verify behavior, not implementation? |
| **Style** | Does the code follow project conventions? Is it readable? |
| **Documentation** | Are public APIs documented? Are user-facing changes reflected in docs? |
| **Performance** | Are there obvious performance concerns? (No premature optimization required) |
| **Security** | Are inputs validated? Are secrets handled correctly? |

### Responding to feedback

!!! tip "Productive reviews"

    - Respond to each comment, even if just with "Done"
    - Ask clarifying questions if feedback is unclear
    - Push fixes as new commits (easier to review incrementally)
    - Mark resolved conversations as resolved

---

## After Merge

### Clean up your branch

```bash
# Switch back to main
git checkout main

# Update your fork
git pull upstream main

# Delete the feature branch locally
git branch -d feat/your-feature-name

# Delete the feature branch on your fork
git push origin --delete feat/your-feature-name
```

### Follow-up tasks

After your PR is merged:

- Verify the change works in the latest `main` build
- Close related issues if not auto-closed by the PR
- Update any tracking discussions or project boards
- Consider if follow-up work is needed (open new issues if so)

---

## Special Cases

### Draft PRs

Use draft PRs for work-in-progress that you want early feedback on:

```bash
gh pr create --draft --title "WIP: streaming trace support"
```

Mark as ready for review when complete:

```bash
gh pr ready
```

### Breaking changes

!!! warning "Breaking changes require discussion"

    Changes that break existing APIs, configuration formats, or CLI interfaces must be discussed in an issue before implementation. Include a migration path in the PR description.

### Documentation-only PRs

Documentation PRs follow the same process but have relaxed requirements:

- No test changes required
- Can be self-merged by maintainers for trivial fixes
- Should still follow Conventional Commits (`docs(scope): description`)
