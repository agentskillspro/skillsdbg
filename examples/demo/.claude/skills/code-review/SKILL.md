---
name: code-review
description: Review staged changes for bugs, missing tests and unclear names. Use when the user asks for a review of their changes before committing.
allowed-tools: Read Grep Bash(git diff *)
---

# Review the staged changes

!`git diff --staged --stat`

For each file: correctness first, then tests, then naming. Quote the line you
are commenting on. Finish with a one-line verdict.
