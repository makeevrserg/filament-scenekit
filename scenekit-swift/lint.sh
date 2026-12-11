#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")"

status=0
swiftlint lint --quiet --force-exclude "$@" || status=$?

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
log="$scratch/build.log"
if ! swift build --build-tests -v --scratch-path "$scratch/build" > "$log" 2>&1; then
    tail -n 80 "$log" >&2
    exit 1
fi
swiftlint analyze --quiet --force-exclude --compiler-log-path "$log" "$@" || status=$?

exit "$status"
