#!/bin/sh
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
scene="${1:?usage: build_scene.sh <scene>  (busy_6.1 | hardwork_9.1 | zen_5.1 | busy_onboarding_1.7)}"
proj="$root/.ignore/reference/scenekit-projects/$scene/proj"
materials="$root/build/materials/$scene"
out="$root/build/scenes/$scene"
test -f "$proj/manifest.json" || { echo "no manifest: $proj/manifest.json" >&2; exit 1; }
"$root/core/target/release/sk-matgen" "$proj/manifest.json" "$materials" --compile desktop
rm -rf "$out"
mkdir -p "$out/materials"
cp "$proj/manifest.json" "$out/manifest.json"
mkdir -p "$out/assets"
if [ -d "$proj/assets" ]; then cp -R "$proj/assets/." "$out/assets/"; fi
cp "$materials"/*.filamat "$materials"/*.params.json "$out/materials/"
echo "scene folder: $out"
