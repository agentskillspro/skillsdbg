import subprocess, sys
since = sys.argv[1] if len(sys.argv) > 1 else ""
log = subprocess.run(["git", "log", "--format=%s", f"{since}..HEAD"], capture_output=True, text=True).stdout
for kind in ("feat", "fix", "docs"):
    items = [l for l in log.splitlines() if l.startswith(kind)]
    if items:
        print(f"{kind}: {len(items)}")
