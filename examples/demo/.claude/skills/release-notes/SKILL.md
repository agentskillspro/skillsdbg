---
name: release-notes
description: Draft release notes from the commits since a tag. Use when the user asks for release notes, a changelog entry or "what changed since".
argument-hint: [since-tag]
allowed-tools: Bash(git log *) Bash(python3 *)
---

# Release notes since $0

Commits:

!`git log --oneline $0..HEAD`

Grouped by type:

!`python3 scripts/group_commits.py $0`

Write the notes following [the style guide](references/style.md): user-facing
changes first, one line each, no commit hashes.
