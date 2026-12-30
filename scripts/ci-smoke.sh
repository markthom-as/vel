#!/usr/bin/env bash
# End-to-end smoke test for daemon/API/CLI startup and minimal behavior.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

BASE_URL="${VEL_API_BASE:-http://127.0.0.1:4130}"
VELD_PID=
MANAGED_VELD=false
SMOKE_LOG_DIR=

fail() {
  echo "[smoke] $*" >&2
  if [[ -n "$SMOKE_LOG_DIR" ]]; then
    echo "[smoke] daemon log: $SMOKE_LOG_DIR/veld.log" >&2
  fi
  exit 1
}

cleanup() {
  if [[ "$MANAGED_VELD" == "true" && -n "$VELD_PID" ]]; then
    if kill -0 "$VELD_PID" 2>/dev/null; then
      kill "$VELD_PID" 2>/dev/null || true
      wait "$VELD_PID" 2>/dev/null || true
    fi
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Compile both executables before the readiness budget starts. Running Cargo
# in the background times the build, and killing Cargo does not reliably
# terminate the child daemon/compiler.
echo "Building smoke executables..."
cargo build --locked -p veld -p vel-cli
TARGET_DIR="$(cargo metadata --locked --no-deps --format-version 1 | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
VELD="$TARGET_DIR/debug/veld"
VEL="$TARGET_DIR/debug/vel"
[[ -x "$VELD" && -x "$VEL" ]] || fail "smoke executables missing"

healthy() {
  curl --connect-timeout 1 --max-time 2 -sf "$BASE_URL/v1/health" >/dev/null
}

if healthy; then
  echo "Using existing veld on $BASE_URL."
else
  echo "Starting veld for smoke test on default config."
  SMOKE_LOG_DIR="$(mktemp -d)"
  "$VELD" > "$SMOKE_LOG_DIR/veld.log" 2>&1 &
  VELD_PID=$!
  MANAGED_VELD=true

  deadline=$((SECONDS + 60))
  while (( SECONDS < deadline )); do
    if healthy; then
      break
    fi
    if ! kill -0 "$VELD_PID" 2>/dev/null; then
      fail "veld exited before becoming healthy"
    fi
    sleep 1
  done

  if ! healthy; then
    fail "veld did not become healthy within 60s after executable launch"
  fi
fi

echo "Verifying CLI health..."
"$VEL" --base-url "$BASE_URL" health

SMOKE_TEXT="Smoke capture $(date +%s)"
CAPTURE_OUTPUT="$("$VEL" --base-url "$BASE_URL" capture "$SMOKE_TEXT" --type quick_note --source smoke 2>&1)"
CAPTURE_ID="$(printf '%s\n' "$CAPTURE_OUTPUT" | sed -n 's/^capture_id: //p' | tr -d '[:space:]')"
if [[ -z "$CAPTURE_ID" ]]; then
  fail "smoke capture did not return capture_id"
fi

echo "Verifying recent captures include $CAPTURE_ID..."
RECENT_JSON="$("$VEL" --base-url "$BASE_URL" recent --limit 5 --json 2>&1)"
printf '%s\n' "$RECENT_JSON" | grep -q "\"capture_id\": \"$CAPTURE_ID\"" || fail "capture missing from recent list"

echo "Running context endpoint..."
"$VEL" --base-url "$BASE_URL" today --json >/dev/null

echo "Running search endpoint..."
SEARCH_JSON="$("$VEL" --base-url "$BASE_URL" search "$SMOKE_TEXT" --json 2>&1)"
printf '%s\n' "$SEARCH_JSON" | grep -q "\"capture_id\": \"$CAPTURE_ID\"" || fail "capture missing from search results"

echo "Smoke test complete."
if [[ -n "$SMOKE_LOG_DIR" ]]; then
  echo "[smoke] daemon log: $SMOKE_LOG_DIR/veld.log"
fi
