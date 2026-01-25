---
name: test-skill
description: A test skill for PromptDbg skill analysis verification
allowed-tools:
  - Read
  - Grep
  - Glob
argument-hint: search-query
---

# Test Skill

Search for $ARGUMENTS in the codebase.

## Instructions

1. Use the Glob tool to find relevant files
2. Use Grep to search for specific patterns
3. Read files to understand context

## Reference Documentation

For API details, see [API Documentation](references/api-docs.md).

## Dynamic Commands

Current git status: `!git status --short`

Session ID: ${CLAUDE_SESSION_ID}
