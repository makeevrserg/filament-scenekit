#!/bin/bash
set -euo pipefail

output="${1:?usage: build-embed.sh <output.dylib>}"
here="$(cd "$(dirname "$0")" && pwd)"

package="$here/build/embed"
mkdir -p "$package"
rsync -a --delete \
  --exclude /Sources/SceneKitCore/sk_ffi.swift --exclude /Sources/SceneKitRenderer/Proto \
  "$here/Package.swift" "$here/Package.resolved" "$here/Sources" "$here/Tests" "$package"

"$here/build-xcframework.sh" --macos-only "$package"
swift build -c release --package-path "$package" --product SceneKitEmbed \
  -Xlinker -exported_symbols_list -Xlinker "$here/SceneKitEmbed.exports"

cp "$package/.build/release/libSceneKitEmbed.dylib" "$output"
otool -l "$output" | sed -n 's/^ *path \(.*\) (offset [0-9]*)$/\1/p' | while IFS= read -r rpath; do
  case "$rpath" in
    /usr/lib/swift | @*) ;;
    *) install_name_tool -delete_rpath "$rpath" "$output" ;;
  esac
done
strip -x "$output"
codesign --force --sign - --identifier libSceneKitEmbed "$output"
