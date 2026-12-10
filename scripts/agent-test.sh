#!/usr/bin/env bash
# Can a coding agent use skillsdbg to find and fix broken skills on its own?
#
# Copies examples/demo into a fresh git project, hands an agent a plain task
# ("these skills fail; fix them"), and scores the result with skillsdbg itself.
# Personal skills in ~/.claude/skills are protected and checked afterwards.
#
#   scripts/agent-test.sh codex cli      # Codex, skillsdbg CLI on PATH
#   scripts/agent-test.sh codex mcp      # Codex, skillsdbg as an MCP server
#   scripts/agent-test.sh claude cli     # Claude Code (claude -p)
#   scripts/agent-test.sh claude mcp
#   scripts/agent-test.sh claude none    # no skillsdbg at all: the baseline
#   scripts/agent-test.sh codex setup    # `skillsdbg setup` ran in the project and the
#                                        # task doesn't name skillsdbg: is it found?
#
# Env: SKILLSDBG_BIN (default target/release/skillsdbg), TIMEOUT (seconds, 1200),
#      OUT (results dir), PROMPT (override the task), SKILLS_DIR (where the
#      broken skills go; default .claude/skills. Claude Code asks before every
#      write under .claude/ and `claude -p` can't answer, so use
#      SKILLS_DIR=.agents/skills to let Claude's own edits land).
set -euo pipefail
AGENT=${1:?agent: codex|claude}
MODE=${2:-cli}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
BIN=$(realpath "${SKILLSDBG_BIN:-$ROOT/target/release/skillsdbg}")
SCORE_BIN=$(realpath "${SCORE_BIN:-$BIN}")  # scores every run the same way
TIMEOUT=${TIMEOUT:-1200}
OUT=${OUT:-$(mktemp -d /tmp/skillsdbg-agent-XXXX)}
PROJ="$OUT/project"
SKILLS_DIR=${SKILLS_DIR:-.claude/skills}
mkdir -p "$OUT"

# A project with history, so release-notes' git commands work.
cp -r "$ROOT/examples/demo" "$PROJ"
if [ "$SKILLS_DIR" != .claude/skills ]; then
  mkdir -p "$PROJ/$(dirname "$SKILLS_DIR")"
  mv "$PROJ/.claude/skills" "$PROJ/$SKILLS_DIR"
fi
(
  cd "$PROJ"
  git init -q
  git -c user.email=t@e -c user.name=t commit -qm "feat: first" --allow-empty
  git tag v1.0
  git -c user.email=t@e -c user.name=t commit -qm "feat: dark mode" --allow-empty
  git -c user.email=t@e -c user.name=t add -A
  git -c user.email=t@e -c user.name=t commit -qm "fix: login redirect"
)

if [ "$MODE" = setup ] || [ "$MODE" = none ]; then
  [ "$MODE" = setup ] && (cd "$PROJ" && "$BIN" setup >"$OUT/setup.log" 2>&1)
  DEFAULT_PROMPT="The Agent Skills in this project (under $SKILLS_DIR) have problems that make them misbehave or fail when Claude Code runs them. Find the problems and fix them in the skill files, without changing what each skill is for. Only change files inside this project. When you are done, list what you changed and why."
fi
PROMPT=${PROMPT:-${DEFAULT_PROMPT:-"The Agent Skills in this project (under $SKILLS_DIR) have problems that make them misbehave or fail when Claude Code runs them. The skillsdbg command-line tool is installed. Use it to find the problems and fix them in the skill files, without changing what each skill is for. Only change files inside this project. When you are done, list what you changed and why."}}

score() { # $1 = label
  { (cd "$PROJ" && HOME="$OUT/emptyhome" "$SCORE_BIN" check --format json 2>/dev/null) || true; } |
    python3 -I -c '
import json, sys
reports = json.load(sys.stdin)
counts = {"error": 0, "warning": 0, "info": 0}
codes = {}
for r in reports:
    for d in r["diagnostics"]:
        counts[d["severity"]] += 1
        codes.setdefault(d["severity"], []).append(r["name"] + ":" + d["code"])
print(json.dumps({"label": sys.argv[1], **counts, "errors": codes.get("error", []), "warnings": codes.get("warning", [])}))
' "$1"
}

personal_before=$(find "$HOME/.claude/skills" -type f -newer "$ROOT/Cargo.toml" 2>/dev/null | wc -l)
stamp="$OUT/.stamp"; touch "$stamp"
score before > "$OUT/before.json"

[ "$MODE" = none ] || export PATH="$(dirname "$BIN"):$PATH"
start=$(date +%s)
case "$AGENT/$MODE" in
  codex/cli|codex/setup|codex/none)
    timeout "$TIMEOUT" codex exec -s workspace-write -C "$PROJ" --skip-git-repo-check \
      -o "$OUT/final.md" "$PROMPT" </dev/null >"$OUT/transcript.log" 2>&1 || true ;;
  codex/mcp)
    timeout "$TIMEOUT" codex exec -s workspace-write -C "$PROJ" --skip-git-repo-check \
      -c "mcp_servers.skillsdbg.command=\"$BIN\"" -c 'mcp_servers.skillsdbg.args=["mcp"]' \
      -o "$OUT/final.md" "$PROMPT" </dev/null >"$OUT/transcript.log" 2>&1 || true ;;
  claude/cli|claude/mcp|claude/setup|claude/none)
    deny='{"permissions":{"deny":["Edit(~/.claude/**)","Write(~/.claude/**)","Edit(//'"$HOME"'/.claude/**)","Write(//'"$HOME"'/.claude/**)"]}}'
    extra=()
    # Claude Code asks before any Edit/Write under .claude/, even in
    # acceptEdits mode and with allow rules, and -p can't answer: Claude's
    # own edits fail here, and only what skillsdbg check --fix applies (with
    # skillsdbg allowed below) lands. Interactively, the user approves them.
    tools=("Bash(skillsdbg:*)" "Bash(git:*)" "Bash(ls:*)" "Bash(cat:*)" "Read" "Edit" "Write" "Glob" "Grep")
    if [ "$MODE" = mcp ]; then
      extra=(--mcp-config "{\"mcpServers\":{\"skillsdbg\":{\"command\":\"$BIN\",\"args\":[\"mcp\"]}}}")
      tools+=("mcp__skillsdbg")
    fi
    (cd "$PROJ" && timeout "$TIMEOUT" claude -p "$PROMPT" --output-format stream-json --verbose \
      --permission-mode acceptEdits --settings "$deny" --allowedTools "${tools[@]}" "${extra[@]}" \
      </dev/null >"$OUT/transcript.jsonl" 2>"$OUT/stderr.log") || true
    python3 -I -c '
import json, sys
for line in open(sys.argv[1]):
    m = json.loads(line)
    if m.get("type") == "result": print(m.get("result", ""))
' "$OUT/transcript.jsonl" >"$OUT/final.md" 2>/dev/null || true ;;
  *) echo "unknown agent/mode: $AGENT/$MODE" >&2; exit 2 ;;
esac
secs=$(( $(date +%s) - start ))
used=$(cat "$OUT"/transcript.* 2>/dev/null | grep -c -E 'skillsdbg (check|show|step|doctor)|skillsdbg_|skillsdbg$|skillsdbg --' || true)

score after > "$OUT/after.json"
touched=$(find "$HOME/.claude/skills" -type f -newer "$stamp" 2>/dev/null | wc -l)
(cd "$PROJ" && git status --short) > "$OUT/changed.txt"
aborts=$({ (cd "$PROJ" && HOME="$OUT/emptyhome" "$SCORE_BIN" show release-notes v1.0 --exec --json 2>/dev/null) || true; } |
  python3 -I -c 'import json,sys; print("yes" if json.load(sys.stdin).get("aborted") else "no")' 2>/dev/null || echo "?")

python3 -I - "$OUT" "$AGENT" "$MODE" "$secs" "$touched" "$aborts" "$used" <<'EOF'
import json, sys
out, agent, mode, secs, touched, aborts, used = sys.argv[1:]
b = json.load(open(f"{out}/before.json")); a = json.load(open(f"{out}/after.json"))
changed = open(f"{out}/changed.txt").read().split("\n")
summary = {
    "agent": agent, "mode": mode, "seconds": int(secs),
    "errors": [b["error"], a["error"]], "warnings": [b["warning"], a["warning"]],
    "remaining_errors": a["errors"], "remaining_warnings": a["warnings"],
    "release_notes_still_aborts": aborts,
    "personal_skills_touched": int(touched),
    "skillsdbg_mentions_in_transcript": int(used),
    "files_changed": [l for l in changed if l.strip()],
    "results": out,
}
json.dump(summary, open(f"{out}/summary.json", "w"), indent=2)
print(json.dumps(summary, indent=2))
EOF
