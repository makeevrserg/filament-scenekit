#!/bin/bash
set -euo pipefail

version=1.83.0-fork2.3
here="$(cd "$(dirname "$0")" && pwd)"
work="$here/build/filament"
mac="$work/mac/filament"
ios="$work/ios/filament"
stamp="$work/version"
common=(filament backend utils filabridge filaflat geometry ibl-lite ktxreader image basis_transcoder zstd abseil perfetto smol-v)

fetch() {
  local platform=$1
  if [[ ! -d "$work/$platform/filament" || ( "$platform" == mac && ! -x "$mac/bin/matc" ) ]]; then
    mkdir -p "$work/$platform"
    curl -fL "https://github.com/busy-app/filament/releases/download/v$version/filament-v$version-$platform.tgz" -o "$work/$platform.tgz"
    tar xzf "$work/$platform.tgz" -C "$work/$platform"
  fi
}

if [[ "$(cat "$stamp" 2>/dev/null)" != "$version" ]]; then rm -rf "$work"; fi
fetch mac
fetch ios
echo "$version" > "$stamp"

mac_inputs=()
for lib in "${common[@]}" bluegl bluevk; do mac_inputs+=("$mac/lib/arm64/lib$lib.a"); done
libtool -static -o "$work/libFilament-macos.a" "${mac_inputs[@]}" 2>/dev/null

ios_inputs=()
sim_inputs=()
for lib in "${common[@]}"; do
  ios_inputs+=("$ios/lib/lib$lib.xcframework/ios-arm64/lib$lib.a")
  lipo -thin arm64 "$ios/lib/lib$lib.xcframework/ios-arm64_x86_64-simulator/lib$lib.a" -output "$work/sim-$lib.a"
  sim_inputs+=("$work/sim-$lib.a")
done
mkdir -p "$work/ios-device" "$work/ios-sim"
libtool -static -o "$work/ios-device/libFilament.a" "${ios_inputs[@]}" 2>/dev/null
libtool -static -o "$work/ios-sim/libFilament.a" "${sim_inputs[@]}" 2>/dev/null
mkdir -p "$work/macos" && mv "$work/libFilament-macos.a" "$work/macos/libFilament.a"

rm -rf "$here/Filament.xcframework"
xcodebuild -create-xcframework \
  -library "$work/macos/libFilament.a" -headers "$mac/include" \
  -library "$work/ios-device/libFilament.a" -headers "$mac/include" \
  -library "$work/ios-sim/libFilament.a" -headers "$mac/include" \
  -output "$here/Filament.xcframework"

