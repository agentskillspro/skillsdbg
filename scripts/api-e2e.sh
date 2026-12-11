#!/usr/bin/env bash
# End-to-end test of the optional account commands against a LOCAL
# AgentSkillsPro API (agentskillspro/api-agentskillspro-com, main) running in
# dev mode, so magic sign-in links are printed to its log. Exercises the real
# device-code login, whoami, share (with redaction), the public trace
# endpoint, logout (key revocation) and the SKILLSDBG_API_KEY path.
# Never point this at production.
#
# Start Postgres and the API (from a checkout of the API repo):
#   docker run -d --rm --name asp-pg -e POSTGRES_USER=asp -e POSTGRES_PASSWORD=asp \
#     -e POSTGRES_DB=asp -p 55440:5432 postgres:16-alpine
#   ASP_ENV=dev ASP_DATABASE_URL=postgres://asp:asp@127.0.0.1:55440/asp \
#     ASP_API_BIND=127.0.0.1:47920 ASP_API_PUBLIC_URL=http://127.0.0.1:47920 \
#     ASP_CONSOLE_URL=http://console.local ASP_EMAIL_DRIVER=console \
#     cargo run -p asp-api > /tmp/api.log 2>&1 &
# then:
#   SKILLSDBG_API_URL=http://127.0.0.1:47920 API_LOG=/tmp/api.log bash scripts/api-e2e.sh
set -euo pipefail
API=${SKILLSDBG_API_URL:-http://127.0.0.1:8080}
API_LOG=${API_LOG:?set API_LOG to the API process log (the dev mailer prints sign-in links there)}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
S=${SKILLSDBG_BIN:-$ROOT/target/debug/skillsdbg}
W=$(mktemp -d)
export SKILLSDBG_API_URL=$API SKILLSDBG_HOME=$W/home NO_COLOR=1
step() { printf '\n== %s\n' "$*"; }
fail() { echo "FAIL: $*"; exit 1; }

# A demo project with git history, so release-notes can run its commands.
cp -r "$ROOT/examples/demo" "$W/proj"
cd "$W/proj"
git init -q && git -c user.email=e2e@example.com -c user.name=e2e commit -qm "feat: first" --allow-empty
git tag v1.0
git -c user.email=e2e@example.com -c user.name=e2e commit -qm "fix: login redirect" --allow-empty
# A secret in the project that a command will print: share must mask it.
printf 'ANTHROPIC_API_KEY=sk-ant-api03-abcdefghijklmnopqrstuvwxyz\n' > .env
mkdir -p .claude/skills/leaky
cat > .claude/skills/leaky/SKILL.md <<'EOF'
---
name: leaky
description: Prints the env file. Use when testing redaction.
allowed-tools: Bash(cat .env)
---
Config: !`cat .env`
EOF

step "whoami before login (expect: not logged in)"
if $S whoami; then fail "whoami succeeded without a login"; fi

step "share without an account (expect: a clear error)"
if $S share fix-issue 42 --yes 2> share.err; then fail "share worked without login"; fi
grep -q "skillsdbg login" share.err || fail "error doesn't say how to log in: $(cat share.err)"
cat share.err

step "skillsdbg login (device flow) in the background"
$S login > login.out 2>&1 &
LOGIN_PID=$!
for _ in $(seq 1 40); do grep -q "enter the code" login.out && break; sleep 0.25; done
cat login.out
CODE=$(sed -n 's/.*enter the code *//p' login.out | tr -d '[:space:]')
[ -n "$CODE" ] || fail "no device code printed"

step "sign in as a user via magic link and approve the code"
curl -fsS -X POST "$API/v1/auth/magic/request" -H 'content-type: application/json' -d '{"email":"skillsdbg-e2e@example.com"}' >/dev/null
sleep 1
LINK=$(grep -o 'http://console.local/auth/callback?token=[^ "\\]*' "$API_LOG" | tail -1)
TOKEN=$(python3 -I -c "import sys,urllib.parse as u; print(u.parse_qs(u.urlparse(sys.argv[1]).query)['token'][0])" "$LINK")
SESSION=$(curl -fsS -X POST "$API/v1/auth/magic/redeem" -H 'content-type: application/json' -d "{\"token\":\"$TOKEN\"}" | python3 -I -c "import json,sys; print(json.load(sys.stdin)['token'])")
curl -fsS -X POST "$API/v1/auth/device/approve" -H "authorization: Bearer $SESSION" -H 'content-type: application/json' -d "{\"user_code\":\"$CODE\"}"; echo
wait $LOGIN_PID
tail -1 login.out
perm=$(stat -c %a "$SKILLSDBG_HOME/credentials.json" 2>/dev/null || stat -f %Lp "$SKILLSDBG_HOME/credentials.json")
[ "$perm" = 600 ] || fail "credentials file mode is $perm, want 600"

step "whoami after login"
$S whoami

step "share a run that executes its commands"
$S share release-notes v1.0 --exec --yes | tee share.out
URL=$(grep -o 'http[^ ]*/t/?id=sdt_[A-Za-z0-9]*' share.out | head -1)
ID=${URL##*id=}
[ -n "$ID" ] || fail "no link in share output"

step "the public endpoint serves it without a token"
curl -fsS "$API/v1/skillsdbg/traces/$ID" > trace.json
python3 -I - "$ID" <<'EOF'
import json, sys
doc = json.load(open("trace.json"))
t = doc["trace"]
assert doc["id"] == sys.argv[1]
assert t["format"] == "skillsdbg.trace/v1", t["format"]
assert t["invocation"]["command"] == "/release-notes v1.0"
assert t["aborted"].startswith("Shell command failed"), t.get("aborted")
assert any(c["status"] == "ran" and c["exit"] == 0 for c in t["commands"])
assert [c["aborts"] for c in t["commands"]] == [False, True], t["commands"]
assert "No such file" in t["commands"][1]["output"], "stderr is part of the output"
print("trace ok:", t["skill"]["name"], "|", t["aborted"])
EOF

step "secrets printed by a command are masked before upload"
$S share leaky --exec --yes > leaky.out
cat leaky.out
LEAKY=$(grep -o 'sdt_[A-Za-z0-9]*' leaky.out | head -1)
curl -fsS "$API/v1/skillsdbg/traces/$LEAKY" > leaky.json
if grep -q "sk-ant-api03" leaky.json; then fail "secret reached the server"; fi
grep -q "\[redacted\]" leaky.json || fail "no redaction marker"
echo "secret masked"

step "a secret passed as an argument is masked in every field"
$S share fix-issue --yes -- "ghp_abcdefghijklmnopqrstuvwxyz0123456789" > arg.out
ARG=$(grep -o 'sdt_[A-Za-z0-9]*' arg.out | head -1)
curl -fsS "$API/v1/skillsdbg/traces/$ARG" > arg.json
if grep -q "ghp_abcdef" arg.json; then fail "argument secret reached the server"; fi
echo "argument masked everywhere"

step "share a saved run as-is"
$S show fix-issue 7 --json > saved.json || true
$S share --trace saved.json --yes > saved.out
grep -q "/t/?id=sdt_" saved.out || fail "no link for the saved trace"

step "CI path: SKILLSDBG_API_KEY with no saved login"
KEY=$(python3 -I -c "import json,sys; print(json.load(open(sys.argv[1]))['token'])" "$SKILLSDBG_HOME/credentials.json")
SKILLSDBG_HOME=$W/ci SKILLSDBG_API_KEY=$KEY $S whoami

step "logout revokes the key skillsdbg created"
$S logout
if SKILLSDBG_HOME=$W/ci SKILLSDBG_API_KEY=$KEY $S whoami 2>/dev/null; then fail "key still works after logout"; fi
echo "(revoked key refused as expected)"
if $S share fix-issue 42 --yes 2>/dev/null; then fail "share worked after logout"; fi

step "the shared trace is still public"
curl -fsS -o /dev/null -w "%{http_code}\n" "$API/v1/skillsdbg/traces/$ID"

echo
echo "E2E OK  ($W)"
