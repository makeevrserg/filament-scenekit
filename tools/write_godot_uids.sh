#!/bin/sh
set -eu

# Writes a <file>.uid next to every script and extension file of a staged addon.
# The UID is derived from the file's res:// path, so every build of the same file gets the same UID.

if [ "$#" -ne 1 ] || [ ! -d "$1" ]; then
  echo "usage: write_godot_uids.sh <addon directory, e.g. stage/addons/scenekit>" >&2
  exit 2
fi
addon="$(cd "$1" && pwd)"
res_root="res://addons/$(basename "$addon")"

if command -v sha256sum > /dev/null; then
  sha256() { sha256sum | cut -c1-16; }
else
  sha256() { shasum -a 256 | cut -c1-16; }
fi

# Godot's ResourceUID text form: base 34, most significant digit first, digits a-y then 0-8.
uid_text() {
  value=$(( 0x$1 & 0x7FFFFFFFFFFFFFFF ))
  text=""
  while :; do
    digit=$(( value % 34 ))
    text="$(printf '%s' abcdefghijklmnopqrstuvwxy012345678 | cut -c$(( digit + 1 )))$text"
    value=$(( value / 34 ))
    [ "$value" -gt 0 ] || break
  done
  printf 'uid://%s\n' "$text"
}

cd "$addon"
find . -type f \( -name '*.gd' -o -name '*.gdshader' -o -name '*.gdshaderinc' -o -name '*.gdextension' \) | sort |
while IFS= read -r file; do
  path="$res_root/${file#./}"
  uid_text "$(printf '%s' "$path" | sha256)" > "$file.uid"
  echo "uid: $path"
done
