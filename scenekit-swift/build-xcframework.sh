#!/bin/bash
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
core="$here/../core"
out="$here/build"
targets=(aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim)

if [[ ! -d "$here/Filament.xcframework" || ! -x "$out/filament/mac/filament/bin/matc" ]]; then
  "$here/fetch-filament.sh"
fi

cd "$core"
for target in "${targets[@]}"; do
  cargo rustc --release -p sk-ffi --lib --crate-type staticlib --target "$target"
done
cargo build --release -p sk-ffi

rm -rf "$out/bindings" "$out/headers" && mkdir -p "$out/headers"
"$core/target/release/uniffi-bindgen" generate --library "$core/target/release/libsk_ffi.dylib" \
  --language swift --out-dir "$out/bindings"
cp "$out/bindings/sk_ffiFFI.h" "$out/headers/"
cp "$out/bindings/sk_ffiFFI.modulemap" "$out/headers/module.modulemap"
mkdir -p "$here/Sources/SceneKitCore"
cp "$out/bindings/sk_ffi.swift" "$here/Sources/SceneKitCore/sk_ffi.swift"

args=()
for target in "${targets[@]}"; do
  args+=(-library "$core/target/$target/release/libsk_ffi.a" -headers "$out/headers")
done
rm -rf "$here/SkFFI.xcframework"
xcodebuild -create-xcframework "${args[@]}" -output "$here/SkFFI.xcframework"

proto_out="$here/Sources/SceneKitRenderer/Proto"
mkdir -p "$proto_out"
swift build -c release --package-path "$here" --product protoc-gen-swift
protoc --plugin=protoc-gen-swift="$here/.build/release/protoc-gen-swift" --swift_out="$proto_out" \
  -I "$core/proto" "$core/proto/sceneapi/v1/scene_api.proto" "$core/proto/sceneapi/v1/scene_description.proto"
