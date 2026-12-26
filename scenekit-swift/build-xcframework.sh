#!/bin/bash
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
core="$here/../core"
targets=(aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim)
package="$here"
case "$#:${1:-}" in
  0:) ;;
  2:--macos-only) targets=(aarch64-apple-darwin); package="$(cd "$2" && pwd)" ;;
  *) echo "usage: build-xcframework.sh [--macos-only <package>]" >&2; exit 2 ;;
esac
out="$package/build"

pick_artifact() {
  local name="$1" messages="$2" matches
  matches="$(printf '%s\n' "$messages" \
    | grep '"reason":"compiler-artifact"' \
    | grep -o "\"[^\"]*/$name\"" \
    | tr -d '"' \
    | sort -u || true)"
  if [[ -z "$matches" || "$matches" == *$'\n'* ]]; then
    echo "cargo reported no single $name artifact: $matches" >&2
    exit 1
  fi
  printf '%s\n' "$matches"
}

"$here/fetch-filament.sh" "$@"

cd "$core"
libraries=()
for target in "${targets[@]}"; do
  messages="$(cargo rustc --release -p sk-ffi --lib --crate-type staticlib --target "$target" \
    --message-format=json-render-diagnostics)"
  library="$(pick_artifact libsk_ffi.a "$messages")"
  libraries+=("$library")
done
messages="$(cargo build --release -p sk-ffi --message-format=json-render-diagnostics)"
bindgen="$(pick_artifact uniffi-bindgen "$messages")"
host_library="$(pick_artifact libsk_ffi.dylib "$messages")"

rm -rf "$out/bindings" "$out/headers" && mkdir -p "$out/headers"
"$bindgen" generate --library "$host_library" --language swift --out-dir "$out/bindings"
cp "$out/bindings/sk_ffiFFI.h" "$out/headers/"
cp "$out/bindings/sk_ffiFFI.modulemap" "$out/headers/module.modulemap"
mkdir -p "$package/Sources/SceneKitCore"
cp "$out/bindings/sk_ffi.swift" "$package/Sources/SceneKitCore/sk_ffi.swift"

args=()
for library in "${libraries[@]}"; do
  args+=(-library "$library" -headers "$out/headers")
done
rm -rf "$package/SkFFI.xcframework"
xcodebuild -create-xcframework "${args[@]}" -output "$package/SkFFI.xcframework"

proto_out="$package/Sources/SceneKitRenderer/Proto"
mkdir -p "$proto_out"
swift build -c release --package-path "$package" --product protoc-gen-swift
protoc --plugin=protoc-gen-swift="$package/.build/release/protoc-gen-swift" --swift_out="$proto_out" \
  -I "$core/proto" "$core/proto/sceneapi/v1/scene_api.proto" "$core/proto/sceneapi/v1/scene_description.proto"
