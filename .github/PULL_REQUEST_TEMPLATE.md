<!--
Thanks for opening a PR! Please fill in this template so reviewers can move fast.

For larger changes (support for another agent, a new command, a new editor
integration), please open a Discussion first to scope the design: https://github.com/agentskillspro/skillsdbg/discussions
-->

## Summary

<!-- One or two sentences: what does this change do and why? -->

## Type of change

<!-- Tick what applies. -->
- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Refactor / internal cleanup
- [ ] CI / build / release
- [ ] Breaking change (bump 0.2 with a migration note)

## Related issues

<!-- "Closes #123", "Relates to #456" -->

## Testing

<!-- How did you verify this works? Include exact commands if useful. -->

- [ ] `cargo test --workspace`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo fmt --all --check`
- [ ] `cargo doc --workspace --no-deps`
- [ ] `skillsdbg show <SKILL.md> <args>` output checked against what the agent actually receives *(if rendering changed)*
- [ ] `cd editors/vscode && npm ci && npm run compile` *(if the extension changed)*
- [ ] `sh -n install.sh && shellcheck install.sh` *(if install.sh changed)*

## Checklist

- [ ] CHANGELOG entry added under `## [Unreleased]` (or this is a docs-only / chore change that doesn't need one)
- [ ] Documentation updated for user-visible changes (README, `docs/`, or the site repo)
- [ ] Commits are focused; the message explains *why*, not just *what*
- [ ] No `Co-Authored-By:` AI trailer unless I actually paired with a person of that name
