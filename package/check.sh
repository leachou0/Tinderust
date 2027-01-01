#!/bin/bash
# Starts a test build, runs check.js in it, takes a picture, and prints the report. Usage: check.sh <program> <name for the results>
here=$(cd "$(dirname "$0")" && pwd); out="$here/../target/check"; mkdir -p "$out"; out=$(cd "$out" && pwd)
export TINDERUST_ROOT="$HOME/.tinderust-check" TINDERUST_SCRIPT="$here/check.js" TINDERUST_REPORT="$out/$2.json" TINDERUST_BIN=3,123456
rm -rf "$TINDERUST_ROOT" "$TINDERUST_REPORT"; mkdir -p "$TINDERUST_ROOT"
"$1" > "$out/$2.log" 2>&1 & app=$!
for _ in $(seq ${WAIT:-90}); do [ -s "$TINDERUST_REPORT" ] && break; kill -0 $app 2>/dev/null || break; sleep 1; done
sleep 1
if [ "$(uname)" = Darwin ]; then screencapture -x "$out/$2.png"; else import -window root "$out/$2.png"; fi
kill $app 2>/dev/null; wait $app 2>/dev/null
echo "--- log"; tail -40 "$out/$2.log"
echo "--- report"; cat "$TINDERUST_REPORT" || { echo "No report"; exit 1; }
! grep -qE 'TIMEOUT|FAILED' "$TINDERUST_REPORT"
