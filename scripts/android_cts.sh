#!/usr/bin/env bash
# Runs the OpenGL ES conformance cases (hodow cts, feature cts_opengles) inside the running Android app through its dashboard and prints the summary.
#   scripts/android_cts.sh [PATTERN] [extra hodow cts args]   PATTERN defaults to 'dEQP-GLES2.functional.negative_api.*'
# The app must be running (`just androidd`); the dashboard is reached with `adb forward`. TIMEOUT_SECS (default 3600) bounds the wait.
set -euo pipefail
PATTERN=${1:-dEQP-GLES2.functional.negative_api.*}
shift || true
PORT=${HODOW_ANDROID_FORWARD_PORT:-17878}
URL=http://localhost:${PORT}
adb forward "tcp:${PORT}" tcp:7878 >/dev/null
curl -sf "${URL}/api/state" >/dev/null || { echo "the dashboard does not answer: start the app first (just androidd)" >&2; exit 1; }

ARGS=$(python3 -I - "$PATTERN" "$@" <<'P'
import json, sys
print(json.dumps({"args": ["cts", "--case", sys.argv[1], "-j", "2", *sys.argv[2:]]}))
P
)
BEFORE=$(( $(date +%s) * 1000 ))
curl -sf -X POST "${URL}/api/jobs" -H 'content-type: application/json' -d "${ARGS}" >/dev/null
echo "submitted: ${ARGS}" >&2

DEADLINE=$(( $(date +%s) + ${TIMEOUT_SECS:-3600} ))
while (( $(date +%s) < DEADLINE )); do
    sleep 5
    RESULT=$(curl -sf "${URL}/api/runs" | python3 -I -c '
import json, sys
before = int(sys.argv[1])
for r in json.load(sys.stdin)["runs"]:
    m = r["meta"]
    if m["module"] == "cts" and m["started_ms"] >= before:
        if m["status"] != "running":
            print(m["id"], m["status"], json.dumps(m.get("summary")))
        break
' "${BEFORE}") || true
    if [[ -n "${RESULT}" ]]; then
        echo "${RESULT}"
        [[ "${RESULT}" == *" succeeded "* ]] && exit 0
        exit 1
    fi
done
echo "timed out waiting for the run" >&2
exit 1
