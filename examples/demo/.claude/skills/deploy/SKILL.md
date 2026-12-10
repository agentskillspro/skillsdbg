---
name: deploy
description: Deploy the app to staging or production. Use when the user asks to deploy, ship or release to an environment.
argument-hint: [environment] [region]
disable-model-invocation: true
allowed-tools: Bash(./scripts/deploy.sh *)
---

# Deploy to $0

Region: $1

Current branch: !`git branch --show-current`

Before deploying, read [the runbook](references/runbok.md) and confirm the
checklist with the user.

Then run `${CLAUDE_SKILL_DIR}/scripts/deploy.sh $0 $1`.
