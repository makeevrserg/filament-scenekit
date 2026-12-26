#!/bin/sh
set -eu

usage="usage: build_godot_extension.sh [--with-tools] [--with-renderer] [--locked]"
root="$(cd "$(dirname "$0")/.." && pwd)"
addon_bin="$root/scenekit-godot/addons/scenekit/bin"
filament_bin="${FILAMENT_BIN:-$root/tools/filament/bin}"
with_tools=false
with_renderer=false
locked=""

for arg in "$@"; do
  case "$arg" in
    --with-tools) with_tools=true ;;
    --with-renderer) with_renderer=true ;;
    --locked) locked="--locked" ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
done

case "$(uname -s)" in
  Darwin) os=macos; library=libsk_godot.dylib; exe="" ;;
  Linux) os=linux; library=libsk_godot.so; exe="" ;;
  MINGW*|MSYS*|CYGWIN*) os=windows; library=sk_godot.dll; exe=".exe" ;;
  *) echo "unsupported host: $(uname -s)" >&2; exit 1 ;;
esac

arch="$(uname -m)"
if [ "$os" != macos ] && [ "$arch" != x86_64 ]; then
  echo "unsupported host architecture for $os: $arch (scenekit.gdextension lists x86_64 only)" >&2
  exit 1
fi

if [ "$with_tools" = true ]; then
  missing=""
  for tool in matc basisu; do
    [ -x "$filament_bin/$tool$exe" ] || missing="$missing $filament_bin/$tool$exe"
  done
  if [ -n "$missing" ]; then
    echo "--with-tools: not found or not executable:$missing (set FILAMENT_BIN)" >&2
    exit 1
  fi
fi

if [ "$with_renderer" = true ]; then
  if [ "$os" = macos ] && [ "$arch" != arm64 ]; then
    echo "--with-renderer: on macOS the Filament renderer builds only on Apple silicon" >&2
    exit 1
  fi
fi

cd "$root/core"
out="$addon_bin/$os"
mkdir -p "$out"
staged="$out/.$library.tmp"

universal=false
if [ "$os" = macos ]; then
  installed_targets="$(rustup target list --installed)"
  if printf '%s\n' "$installed_targets" | grep -qx aarch64-apple-darwin \
    && printf '%s\n' "$installed_targets" | grep -qx x86_64-apple-darwin; then
    universal=true
  fi
fi

if [ "$universal" = true ]; then
  build_json="$(cargo build --release -p sk-godot $locked --message-format=json-render-diagnostics \
    --target aarch64-apple-darwin --target x86_64-apple-darwin)"
else
  build_json="$(cargo build --release -p sk-godot $locked --message-format=json-render-diagnostics)"
fi
artifacts="$(printf '%s\n' "$build_json" \
  | grep '"reason":"compiler-artifact"' \
  | grep -o "\"[^\"]*[/\\\\]$library\"" \
  | tr -d '"' \
  | sed 's/\\\\/\\/g')"

single_artifact() {
  matches="$(printf '%s\n' "$artifacts" | grep -F "$1" || true)"
  if [ -z "$matches" ] || [ "$(printf '%s\n' "$matches" | wc -l)" -ne 1 ]; then
    echo "cargo reported no single $library artifact matching '$1':" >&2
    printf '%s\n' "$artifacts" >&2
    exit 1
  fi
  if [ "$os" = windows ]; then
    cygpath -u "$matches"
  else
    printf '%s\n' "$matches"
  fi
}

if [ "$universal" = true ]; then
  arm64_library="$(single_artifact /aarch64-apple-darwin/)"
  x86_64_library="$(single_artifact /x86_64-apple-darwin/)"
  lipo -create "$arm64_library" "$x86_64_library" -output "$staged"
else
  host_library="$(single_artifact "$library")"
  cp "$host_library" "$staged"
fi
mv -f "$staged" "$out/$library"
echo "library: $out/$library"

if [ "$with_tools" = true ]; then
  mkdir -p "$out/tools"
  for tool in matc basisu; do
    cp "$filament_bin/$tool$exe" "$out/tools/.$tool$exe.tmp"
    mv -f "$out/tools/.$tool$exe.tmp" "$out/tools/$tool$exe"
    echo "tool: $out/tools/$tool$exe"
  done
fi

if [ "$with_renderer" = true ]; then
  kotlin="$root/scenekit-kotlin"
  cd "$kotlin"
  env -u CARGO_TARGET_DIR -u CARGO_BUILD_TARGET_DIR -u CARGO_BUILD_TARGET \
    ./gradlew :scenekit-godot:stageRenderer --console=plain
  rm -rf "$out/.renderer.tmp" "$out/.renderer.old"
  cp -R "$kotlin/godot/build/renderer" "$out/.renderer.tmp"
  : > "$out/.renderer.tmp/.gdignore"
  if [ -d "$out/renderer" ]; then mv "$out/renderer" "$out/.renderer.old"; fi
  mv "$out/.renderer.tmp" "$out/renderer"
  rm -rf "$out/.renderer.old"
  echo "renderer: $out/renderer"
fi
