#!/bin/bash
set -uo pipefail

repo="$(cd "$(dirname "$0")/../../../.." && pwd)"
bin="$repo/scenekit-swift/build/filament/mac/filament/bin"
fail=0

check() {
    if eval "$2" >/dev/null 2>&1; then
        echo "OK   $1"
    else
        echo "FAIL $1 -> $3"
        fail=1
    fi
}

check "xcodegen" "command -v xcodegen" "brew install xcodegen"
check "matc and basisu" "[ -x '$bin/matc' ] && [ -x '$bin/basisu' ]" "scenekit-swift/build-xcframework.sh"
check "SkFFI.xcframework" "[ -d '$repo/scenekit-swift/SkFFI.xcframework' ]" "scenekit-swift/build-xcframework.sh"
for scene in busy hardwork zen; do
    check "reference/trd/$scene.trd" "[ -f '$repo/reference/trd/$scene.trd' ]" "ask the owner for the .trd or set TRD_DIR"
done

device=$(xcrun devicectl list devices --json-output - 2>/dev/null | python3 -c '
import json, sys
for d in json.load(sys.stdin)["result"]["devices"]:
    hw, link = d.get("hardwareProperties", {}), d.get("connectionProperties", {})
    if hw.get("reality") == "physical" and hw.get("deviceType") == "iPhone" and link.get("tunnelState") == "connected":
        print(hw["udid"], d["deviceProperties"]["name"])
        break
')
if [ -n "$device" ]; then
    echo "OK   iPhone connected: $device"
else
    echo "FAIL no connected iPhone -> connect one by cable or set DEVICE=<udid>"
    fail=1
fi

team="${TEAM:-$(rg -o -N -m1 --no-filename 'DEVELOPMENT_TEAM=\w+' "$repo/.ignore/bench" -g 'build-*.log' 2>/dev/null | head -1 | cut -d= -f2)}"
if [ -n "$team" ]; then
    echo "OK   TEAM=$team"
else
    echo "FAIL no TEAM -> ask the owner for the Apple team id"
    fail=1
fi

exit "$fail"
