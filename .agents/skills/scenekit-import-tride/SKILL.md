---
name: scenekit-import-tride
description: 'Use when a Tride scene (.trd file) must be converted into a SceneKit scene folder that consumers read, including phrases like import tride scene, convert .trd, tride to scenekit, scenekit-tride-converter. Not for exporting a Godot scene (scenekit-export) or for benchmarking against TrideKit (scenekit-compare-tride).'
---

# Import a Tride scene

Chain: `.trd (zip) → unzip → scenekit-tride-converter → sk-matgen → sk-pack`. Output: `build/scenes/<name>/`, the same layout as a Godot export (`godot_<scene>`), so consumers load it the same way. It does not produce a `.tscn`: Godot has no importer for it, and this chain writes no Godot project files.

## Steps

1. Pick the input: `reference/trd/<name>.trd` (gitignored; `busy`, `hardwork`, `zen`) or a path the user gives. Missing → stop and report.
2. Build the tools (never `sk-godot`):
   ```sh
   cargo build --release --manifest-path scenekit-tride-converter/Cargo.toml --bin scenekit-tride-converter
   (cd core && cargo build --release -p sk-matgen -p sk-pack)
   ```
   `matc` and `basisu` must exist in `tools/filament/bin/` or `scenekit-swift/build/filament/mac/filament/bin/`. Missing → stop and report.
3. Convert (set `NAME`, `TRD`, `FB` = the absolute path of the bin dir from step 2; sk-pack fails on a relative `--basisu`):
   ```sh
   OUT=build/scenes/$NAME
   rm -rf "$OUT" && mkdir -p "$OUT" && unzip -q "$TRD" -d "$OUT"
   rm -rf "$OUT/assets/materials"
   scenekit-tride-converter/target/release/scenekit-tride-converter "$OUT/manifest.json"
   core/target/release/sk-matgen "$OUT/manifest.json" "$OUT/materials" --compile desktop --matc "$FB/matc"
   core/target/release/sk-matgen "$OUT/manifest.json" "$OUT/materials-ios" --compile ios --matc "$FB/matc"
   core/target/release/sk-pack "$OUT" --basisu "$FB/basisu"
   ```
   The converter rewrites the manifest in place when given one path; with two paths it writes to the second. Any non-zero exit → show the output, stop.
4. Check `$OUT/packed/manifest.json`, `$OUT/packed/astc/`, `$OUT/materials/*.filamat`. Any sk-pack `BELOW TARGET` → report it.
5. Android: `sk-matgen "$OUT/manifest.json" "$OUT/materials-android" --compile android --matc "$FB/matc"`.
6. App-ready copy (what apps bundle). Keep `$OUT` as the build folder; copy and strip:
   ```sh
   APP=build/scenes-app/$NAME && rm -rf "$APP" && mkdir -p "$(dirname "$APP")" && cp -R "$OUT" "$APP"
   rm -rf "$APP/manifest.json" "$APP"/materials/*.params.json "$APP"/materials/*.mat "$APP/assets/textures" "$APP/assets/datablocks"
   ```
   Keep `packed/`, `materials/*.filamat`, `materials-ios/` (iOS) or `materials-android/` (Android), and the rest of `assets/`. Drop the other platform's materials. Drop `packed/textures/` only if every target GPU supports ASTC.
   Store `.filamat` and `.skmesh` uncompressed in the app (`androidResources.noCompress += listOf("filamat", "skmesh")`). Copy `$APP` into the app's scenes folder (the consumer decides where; ask if unknown).

## Rules

- `.trd` is the Tride source of truth: never edit it, work in `build/scenes/`.
- Use a `matc` from the Filament release of the runtime (`busy-app/filament` 1.83.0-fork2.3).
- This is not a look proof. For "is the picture the same as Tride" use `scenekit-compare-tride` (`look`).
