---
name: scenekit-export
description: 'Use when a SceneKit scene must be exported from Godot, its materials recompiled for Android or iOS, or a scene folder packaged into a consumer app, including phrases like export the scene, rebuild materials, sk-matgen, sk-pack, godot_<scene>. Not for editing the Godot addon or verifying that the look is unchanged (scenekit-verify-look).'
---

# SceneKit scene export

Export chain: `Godot headless → manifest.json + assets → sk-matgen → sk-pack`. Output: `build/scenes/godot_<scene>/`.

## Steps

1. Build the tools (release, never `sk-godot`):
   `cd core && cargo build --release -p sk-matgen -p sk-pack`
   Check `tools/filament/bin/matc` and `basisu` exist. Missing → stop and report; a fresh clone does not have them.
2. Export headless. Never kill or reuse the running editor. To leave the editor's project untouched, export from a copy in a temp dir.
   ```sh
   GODOT=/Applications/Godot.app/Contents/MacOS/Godot   # Godot 4.7.x executable
   PROJECT=<dir with project.godot and addons/scenekit>  # the separate Godot project with the addon; ask if unknown
   "$GODOT" --headless --path "$PROJECT" --script res://addons/scenekit/export_cli.gd -- \
     res://scenes/<scene>.tscn "$(git rev-parse --show-toplevel)/build/scenes/godot_<name>"
   ```
   If `GODOT` or `PROJECT` does not exist on this machine, stop and ask where they are.
   Always pass the explicit output dir. Without it the exporter writes `build/scenes/<scene_with_underscores>`, a stray folder consumers do not read.
   Exit code 0 only when export, sk-matgen and sk-pack all succeed. Non-zero → show output, stop.
3. Check the folder has `packed/manifest.json`, `packed/astc/`, `materials/*.filamat`. sk-pack prints PSNR per texture: any `BELOW TARGET` → report it.
4. Per target (the exporter only compiles Metal `desktop`):
   - Android: recompile every `.mat` with `sk-matgen <manifest> <out> --compile android` (or matc `-p mobile -a opengl -a vulkan`).
   - iOS mobile shaders: `core/target/release/sk-matgen <scene>/manifest.json <scene>/materials-ios --compile ios --matc scenekit-swift/build/filament/mac/filament/bin/matc`. Run it before stripping source assets. Regenerate both sets when the manifest changes.
5. Packaging into an app:
   - Store `.filamat` and `.skmesh` uncompressed (`androidResources.noCompress += listOf("filamat", "skmesh")`).
   - With `packed/manifest.json` present, drop `manifest.json`, `materials/*.params.json`, `materials/*.mat`, `assets/textures/**`, `assets/datablocks/**`. Keep the rest of `assets/` (environment maps).
   - Drop `packed/textures/**` (RGBA8 fallback) only when every target GPU supports ASTC; otherwise textures vanish ("image missing").
   - Desktop keeps the desktop `.filamat`; Android must not.

## Rules

- The Godot exporter runs sk-matgen and sk-pack with hard-coded paths under `~/Desktop/scenekit` and passes no `--matc`/`--basisu`. If this checkout is elsewhere, the export step reports "not found": run the sk-matgen and sk-pack steps by hand (`core/target/release/sk-matgen <dir>/manifest.json <dir>/materials --compile desktop --matc tools/filament/bin/matc`, then `core/target/release/sk-pack <dir> --basisu tools/filament/bin/basisu`) or ask the owner to fix the paths in the addon.
- Use a `matc` from the same Filament line as the runtime (1.81).
- Do not rebuild `libsk_godot.dylib` while an editor has it loaded.
- Scene edits go through the editor where possible; a text-edited `.tscn` needs a reload there.
