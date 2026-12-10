---
name: fix-issue
description: Fix a GitHub issue end to end. Use when the user asks to fix, resolve or work on an issue by number.
argument-hint: [issue-number]
arguments: [issue]
allowed-tools: Bash(gh issue view *) Read Grep Edit
---

# Fix issue #$issue

Issue details, fetched before you start:

!`gh issue view "$issue" --json title,body,labels 2>/dev/null || echo "(gh not available: ask the user to paste the issue)"`

1. Reproduce the problem with a failing test.
2. Fix it with the smallest change that makes the test pass.
3. Summarize the root cause in one paragraph.
