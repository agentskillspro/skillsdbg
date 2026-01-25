#!/usr/bin/env bash
#
# PromptDbg Interactive Demo (Real API Calls)
# ============================================
# Demonstrates PromptDbg CLI capabilities using actual LLM API calls.
#
# Usage:
#   ./demo.sh                     # Full demo with OpenAI/Anthropic
#   ./demo.sh --no-color          # Plain output without ANSI colors
#   ./demo.sh --dry-run           # Show commands without executing
#   ./demo.sh --with-tests        # Include test generation step
#   ./demo.sh --full-debug        # Include full debug mode step
#
# Environment:
#   OPENAI_API_KEY      - Required (or ANTHROPIC_API_KEY)
#   OPENAI_MODEL        - Optional, defaults to gpt-4 (recommend: gpt-4o-mini)
#   ANTHROPIC_MODEL     - Optional, defaults to claude-sonnet-4-20250514
#

set -euo pipefail

# --- Configuration ---
NO_COLOR=false
DRY_RUN=false
WITH_TESTS=false
FULL_DEBUG=false

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
BINARY="${SCRIPT_DIR}/target/release/promptdbg"
TEMPLATE="${SCRIPT_DIR}/scripts/customer-support.prompt.rtpl"
CONTEXT="${SCRIPT_DIR}/scripts/customer-support.ctx.json"

API_CALLS=0

# --- Parse arguments ---
for arg in "$@"; do
  case $arg in
    --no-color) NO_COLOR=true ;;
    --dry-run) DRY_RUN=true ;;
    --with-tests) WITH_TESTS=true ;;
    --full-debug) FULL_DEBUG=true ;;
    --help|-h)
      echo "Usage: $0 [OPTIONS]"
      echo ""
      echo "Options:"
      echo "  --no-color      Disable colored output"
      echo "  --dry-run       Show commands without executing them"
      echo "  --with-tests    Include test generation step (+2 API calls)"
      echo "  --full-debug    Include full debug mode step (+2 API calls)"
      echo "  --help, -h      Show this help message"
      echo ""
      echo "Environment variables:"
      echo "  OPENAI_API_KEY      Your OpenAI API key"
      echo "  OPENAI_MODEL        Model to use (default: gpt-4, recommend: gpt-4o-mini)"
      echo "  ANTHROPIC_API_KEY   Your Anthropic API key (alternative to OpenAI)"
      echo "  ANTHROPIC_MODEL     Model to use (default: claude-sonnet-4-20250514)"
      exit 0
      ;;
  esac
done

# --- Colors ---
if [[ "$NO_COLOR" == "true" ]]; then
  RESET="" BOLD="" DIM=""
  RED="" GREEN="" YELLOW="" BLUE="" CYAN="" MAGENTA=""
else
  RESET="\033[0m" BOLD="\033[1m" DIM="\033[2m"
  RED="\033[31m" GREEN="\033[32m" YELLOW="\033[33m"
  BLUE="\033[34m" CYAN="\033[36m" MAGENTA="\033[35m"
fi

# --- Spinner ---
SPINNER_PID=""

# Check if running interactively
if [[ -t 0 ]]; then
  INTERACTIVE=true
else
  INTERACTIVE=false
fi

spinner_start() {
  local msg="${1:-Waiting for API response...}"
  if [[ "$DRY_RUN" == "true" ]] || [[ "$INTERACTIVE" == "false" ]]; then
    # In non-interactive mode, just print the message once
    printf "  ${DIM}%s${RESET}\n" "$msg"
    return
  fi
  (
    local chars='|/-\'
    local i=0
    while true; do
      printf "\r  ${DIM}%s %c${RESET}" "$msg" "${chars:$i:1}"
      i=$(( (i + 1) % 4 ))
      sleep 0.1
    done
  ) &
  SPINNER_PID=$!
  disown "$SPINNER_PID" 2>/dev/null || true
}

spinner_stop() {
  if [[ -n "${SPINNER_PID:-}" ]]; then
    kill "$SPINNER_PID" 2>/dev/null || true
    wait "$SPINNER_PID" 2>/dev/null || true
    printf "\r\033[K"
    SPINNER_PID=""
  fi
}

# --- Cleanup on exit ---
cleanup() {
  spinner_stop
  # Remove temp files if any
  [[ -n "${TEMP_TEMPLATE:-}" ]] && rm -f "$TEMP_TEMPLATE" 2>/dev/null || true
  printf "\n${DIM}Demo ended.${RESET}\n"
}
trap cleanup EXIT INT TERM

# --- Helpers ---
output() {
  printf "%b\n" "$1"
}

section() {
  printf "\n${BOLD}${MAGENTA}--- %s ---${RESET}\n\n" "$1"
  sleep 0.3
}

act_header() {
  printf "\n\n${BOLD}${BLUE}======================================================${RESET}\n"
  printf "${BOLD}${BLUE}  %s${RESET}\n" "$1"
  printf "${BOLD}${BLUE}======================================================${RESET}\n\n"
  sleep 0.5
}

show_command() {
  printf "${BOLD}${GREEN}\$ %s${RESET}\n" "$1"
}

explain() {
  printf "${DIM}%s${RESET}\n\n" "$1"
}

run_cmd() {
  local display_cmd="$1"
  shift
  local needs_api="$1"
  shift
  local cmd=("$@")

  show_command "$display_cmd"

  if [[ "$DRY_RUN" == "true" ]]; then
    output "${DIM}[dry-run] Would execute: ${cmd[*]}${RESET}"
    echo
    return 0
  fi

  local tmpout
  tmpout=$(mktemp)
  local tmperr
  tmperr=$(mktemp)

  if [[ "$needs_api" == "true" ]]; then
    spinner_start "Calling LLM API..."
    ((API_CALLS+=2)) || true  # Most commands make ~2 calls
  fi

  local exit_code=0
  "${cmd[@]}" >"$tmpout" 2>"$tmperr" || exit_code=$?

  if [[ "$needs_api" == "true" ]]; then
    spinner_stop
  fi

  if [[ $exit_code -ne 0 ]]; then
    printf "${RED}Command failed (exit code: %d)${RESET}\n" "$exit_code"
    if [[ -s "$tmperr" ]]; then
      printf "${RED}%s${RESET}\n" "$(cat "$tmperr")"
    fi
    if [[ "$INTERACTIVE" == "true" ]]; then
      printf "\n${YELLOW}Continue demo? [Y/n]${RESET} "
      read -r yn < /dev/tty || yn="y"
      if [[ "$yn" =~ ^[Nn]$ ]]; then
        rm -f "$tmpout" "$tmperr"
        exit 1
      fi
    else
      # In non-interactive mode, auto-continue
      printf "${DIM}(auto-continuing in non-interactive mode)${RESET}\n"
    fi
    rm -f "$tmpout" "$tmperr"
    return 1
  fi

  cat "$tmpout"
  echo
  rm -f "$tmpout" "$tmperr"
  return 0
}

# --- Pre-flight checks ---
check_binary() {
  if [[ ! -x "$BINARY" ]]; then
    output "${RED}Binary not found at: $BINARY${RESET}"
    output "Build with: ${CYAN}cargo build --release${RESET}"
    if [[ "$INTERACTIVE" == "true" ]]; then
      printf "\n${YELLOW}Build now? [y/N]${RESET} "
      read -r yn < /dev/tty || yn="n"
      if [[ "$yn" =~ ^[Yy]$ ]]; then
        output "\nBuilding..."
        (cd "$SCRIPT_DIR" && cargo build --release) || {
          output "${RED}Build failed${RESET}"
          exit 1
        }
        output "${GREEN}Build complete.${RESET}\n"
      else
        exit 1
      fi
    else
      output "${DIM}(non-interactive mode: run 'cargo build --release' first)${RESET}"
      exit 1
    fi
  fi
}

check_api_key() {
  if [[ -z "${OPENAI_API_KEY:-}" ]] && [[ -z "${ANTHROPIC_API_KEY:-}" ]]; then
    output "${RED}ERROR: No API key found.${RESET}"
    output ""
    output "Set one of these environment variables:"
    output "  ${CYAN}export OPENAI_API_KEY=\"sk-...\"${RESET}"
    output "  ${CYAN}export ANTHROPIC_API_KEY=\"sk-ant-...\"${RESET}"
    output ""
    output "Optionally set the model (recommended for cost savings):"
    output "  ${CYAN}export OPENAI_MODEL=\"gpt-4o-mini\"${RESET}"
    exit 1
  fi

  if [[ -n "${OPENAI_API_KEY:-}" ]]; then
    PROVIDER="OpenAI"
    MODEL="${OPENAI_MODEL:-gpt-4}"
  else
    PROVIDER="Anthropic"
    MODEL="${ANTHROPIC_MODEL:-claude-sonnet-4-20250514}"
  fi
}

check_files() {
  if [[ ! -f "$TEMPLATE" ]]; then
    output "${RED}Template file not found: $TEMPLATE${RESET}"
    exit 1
  fi
  if [[ ! -f "$CONTEXT" ]]; then
    output "${RED}Context file not found: $CONTEXT${RESET}"
    exit 1
  fi
}

# ============================================================================
# DEMO START
# ============================================================================

printf "\n${BOLD}${CYAN}"
cat << 'BANNER'
  ____                       _   ____  _
 |  _ \ _ __ ___  _ __ ___ | |_|  _ \| |__   __ _
 | |_) | '__/ _ \| '_ ` _ \| __| | | | '_ \ / _` |
 |  __/| | | (_) | | | | | | |_| |_| | |_) | (_| |
 |_|   |_|  \___/|_| |_| |_|\__|____/|_.__/ \__, |
                                              |___/
BANNER
printf "${RESET}\n"
output "${DIM}  Debug your LLM prompts like code${RESET}"
output "${DIM}  Live Demo - Real API Calls${RESET}\n"

# Run pre-flight checks
check_binary
check_api_key
check_files

output "Provider: ${BOLD}$PROVIDER${RESET} | Model: ${BOLD}$MODEL${RESET}"
if [[ "$DRY_RUN" == "true" ]]; then
  output "${YELLOW}Mode: DRY RUN (no API calls will be made)${RESET}"
fi
output ""

output "This demo analyzes a ${BOLD}customer support prompt${RESET} that contains"
output "intentional issues: conflicting rules, unreachable conditions, and"
output "missing safety guardrails. We'll discover and fix them using PromptDbg."
output ""
sleep 1

# ============================================================================
act_header "Act 1: Setup & Discovery (No API Calls)"
# ============================================================================

# --- Step 1: Config ---
section "Step 1: Check Provider Configuration"

explain "The 'config' command shows which LLM provider was auto-detected from
environment variables. This helps verify your setup before making API calls."

run_cmd "promptdbg config" "false" "$BINARY" config

# --- Step 2: Render ---
section "Step 2: Render the Template"

explain "The 'render' command evaluates the template with context data, resolving
variables and conditionals WITHOUT calling the LLM. This is useful for verifying
that your template structure is correct before running expensive API calls."

run_cmd "promptdbg render scripts/customer-support.prompt.rtpl --context-file scripts/customer-support.ctx.json" \
  "false" \
  "$BINARY" render "$TEMPLATE" --context-file "$CONTEXT"

# --- Step 3: Template Debug ---
section "Step 3: Template Debug (Variables & Branches)"

explain "The 'debug --template-only' command shows detailed information about how
the template was evaluated: which variables were used, which branches were taken,
and how loops were expanded. This helps catch template logic errors early."

CONTEXT_JSON=$(cat "$CONTEXT")
run_cmd "promptdbg debug scripts/customer-support.prompt.rtpl --context '...' --template-only" \
  "false" \
  "$BINARY" debug "$TEMPLATE" -c "$CONTEXT_JSON" --template-only

# ============================================================================
act_header "Act 2: Analysis & Fixing (API Calls)"
# ============================================================================

# --- Step 4: Analyze ---
section "Step 4: Analyze for Issues"

explain "The 'analyze' command uses the LLM to generate an Intermediate Representation (IR)
of your prompt, identifying rules, conditions, and breakpoints. It then runs a linter
to detect issues like conflicting instructions, unreachable code, and missing safety
guardrails. This typically makes 2 API calls."

run_cmd "promptdbg analyze scripts/customer-support.prompt.rtpl" \
  "true" \
  "$BINARY" analyze "$TEMPLATE"

# --- Step 5: Fix (preview) ---
section "Step 5: Preview Suggested Fixes"

explain "The 'fix' command suggests automatic repairs for the issues found during analysis.
Without --apply, it shows what would be changed without modifying the file. This makes
2-3 API calls (analysis + fix generation)."

run_cmd "promptdbg fix scripts/customer-support.prompt.rtpl" \
  "true" \
  "$BINARY" fix "$TEMPLATE"

# --- Step 6: Fix (apply to temp copy) ---
section "Step 6: Apply Fixes (to temporary copy)"

explain "Now we'll apply the fixes to a temporary copy of the template and show
the resulting diff. The original file remains unchanged so the demo is repeatable."

TEMP_TEMPLATE=$(mktemp --suffix=.prompt.rtpl)
cp "$TEMPLATE" "$TEMP_TEMPLATE"

run_cmd "promptdbg fix <temp-copy> --apply" \
  "true" \
  "$BINARY" fix "$TEMP_TEMPLATE" --apply

output "${BOLD}Diff (original vs fixed):${RESET}"
diff --color=auto "$TEMPLATE" "$TEMP_TEMPLATE" || true
echo

rm -f "$TEMP_TEMPLATE"
TEMP_TEMPLATE=""

# ============================================================================
act_header "Act 3: Execution (API Calls)"
# ============================================================================

# --- Step 7: Breakpoints ---
section "Step 7: Suggest Breakpoints"

explain "The 'breakpoints' command analyzes your prompt and suggests where to
set breakpoints for debugging. Each suggestion includes a confidence score based
on the complexity and importance of that section. Makes 2 API calls."

run_cmd "promptdbg breakpoints scripts/customer-support.prompt.rtpl" \
  "true" \
  "$BINARY" breakpoints "$TEMPLATE"

# --- Step 8: Full Debug (optional) ---
if [[ "$FULL_DEBUG" == "true" ]]; then
  section "Step 8: Full Debug Mode"

  explain "The 'debug' command (without --template-only) runs the full prompt
through the LLM and captures an execution trace showing which rules were
applied and how the model reasoned through the request."

  run_cmd "promptdbg debug scripts/customer-support.prompt.rtpl --context '...'" \
    "true" \
    "$BINARY" debug "$TEMPLATE" -c "$CONTEXT_JSON"
fi

# --- Step 9: Run ---
section "Step $([[ "$FULL_DEBUG" == "true" ]] && echo "9" || echo "8"): Execute the Prompt"

explain "The 'run' command executes your prompt with the given context and returns
the LLM's response. This is what you'd use in production to get actual results.
Makes 2 API calls (IR generation + execution)."

run_cmd "promptdbg run scripts/customer-support.prompt.rtpl --context-file scripts/customer-support.ctx.json" \
  "true" \
  "$BINARY" run "$TEMPLATE" --context-file "$CONTEXT"

# --- Step 10: Test generation (optional) ---
if [[ "$WITH_TESTS" == "true" ]]; then
  section "Step 10: Generate Test Cases"

  explain "The 'test' command generates test cases for a specific rule or condition
in your prompt. It creates positive tests (should pass), negative tests (should fail),
and edge cases (boundary conditions). Makes 2 API calls."

  run_cmd "promptdbg test scripts/customer-support.prompt.rtpl --node RULE:REFUND_POLICY" \
    "true" \
    "$BINARY" test "$TEMPLATE" --node RULE:REFUND_POLICY
fi

# ============================================================================
# SUMMARY
# ============================================================================

printf "\n\n${BOLD}${BLUE}======================================================${RESET}\n"
printf "${BOLD}${BLUE}  Demo Complete${RESET}\n"
printf "${BOLD}${BLUE}======================================================${RESET}\n\n"

output "${BOLD}What we demonstrated:${RESET}"
output ""
output "  ${GREEN}1.${RESET} ${BOLD}config${RESET}           - Auto-detected provider from environment"
output "  ${GREEN}2.${RESET} ${BOLD}render${RESET}           - Template rendering without API calls"
output "  ${GREEN}3.${RESET} ${BOLD}debug --template${RESET} - Variable and branch inspection"
output "  ${GREEN}4.${RESET} ${BOLD}analyze${RESET}          - IR generation + linting (found issues!)"
output "  ${GREEN}5.${RESET} ${BOLD}fix${RESET}              - Suggested automatic repairs"
output "  ${GREEN}6.${RESET} ${BOLD}fix --apply${RESET}      - Applied fixes to temp copy"
output "  ${GREEN}7.${RESET} ${BOLD}breakpoints${RESET}      - Suggested debugging breakpoints"
[[ "$FULL_DEBUG" == "true" ]] && output "  ${GREEN}8.${RESET} ${BOLD}debug${RESET}            - Full execution trace"
output "  ${GREEN}$([[ "$FULL_DEBUG" == "true" ]] && echo "9" || echo "8").${RESET} ${BOLD}run${RESET}              - Executed prompt with real LLM response"
[[ "$WITH_TESTS" == "true" ]] && output " ${GREEN}10.${RESET} ${BOLD}test${RESET}             - Generated test cases for refund policy"
output ""
if [[ "$DRY_RUN" == "false" ]]; then
  output "Provider: ${BOLD}$PROVIDER${RESET} | Model: ${BOLD}$MODEL${RESET}"
  output "Estimated API calls: ${BOLD}~$API_CALLS${RESET}"
fi
output ""
output "${DIM}Learn more: https://github.com/anthropics/promptdbg${RESET}"
output "${DIM}Install:    cargo install promptdbg${RESET}"
output ""
