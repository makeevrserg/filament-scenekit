---
name: scenekit-verify-look
description: 'Use when a change to the SceneKit Rust core, renderer, shaders, asset packing or performance code must be proven not to change the picture, including phrases like did the look change, is it identical, compare frames, PSNR, checksum, sk-frame-bench. Not for exporting scenes (scenekit-export) or for tuning performance without a look check.'
---

# Prove the look is unchanged

Every optimization must be output-identical, or the difference shown to be below noise. Pick the layer you touched, run it before and after, compare.

## Rust core (`core/sk-core`, `sk-api`)

1. Get a baseline: build the revision before your change in a separate target dir (`git worktree add /tmp/base <rev>`, then `cd /tmp/base/core && cargo build --release -p sk-api --bin sk-frame-bench`). Never overwrite `core/target/`.
2. Build the candidate the same way. Run both with the same scene manifest (no manifest is tracked: use an exported `build/scenes/<scene>/manifest.json`, or ask which one):
   `<bin>/release/sk-frame-bench <manifest.json> <seconds> [start] [dump] [motion]`
   `start` and `motion` are literal words, not flags. Use `start` (fires triggers) and `motion` when the change touches cloner motion.
3. `data_checksum` and `content_checksum` must match. `frame_checksum` may differ only if the proto schema changed; otherwise it must match too.
   Mismatch → the change altered output: show both lines, stop. A checksum match proves Rust output only, not pixels.

## Assets (`sk-pack`, textures, meshes)

`core/target/release/sk-pack <scene folder> --basisu tools/filament/bin/basisu` verifies source against packed (not baseline against candidate), and rewrites `packed/`: use a disposable copy. It checks identical `SceneDescription` and byte-identical frames for 240 ticks. Failure aborts the pack. Also read its PSNR report: sRGB textures below 40 dB are `BELOW TARGET`.

## Renderer (Kotlin or Swift)

1. Offscreen capture per frame with a deterministic frame clock.
2. Dithering and TAA off for exact comparison.
3. Compare SHA-256 per frame, or PSNR where exact equality is not expected (GPU path vs CPU path: 55 dB worst was accepted before).
- Swift, headless on macOS: `cd scenekit-swift && swift run scenekit-capture <scene-folder> <output-prefix> <width> <height> <frame>...` (frame indices, 1/60 s steps; `540 1170 30 90` writes frames 30 and 90). No switches for dithering or TAA.
- Kotlin: the harness is `.ignore/kbench`, which is untracked and may be missing on this machine. If absent, say so and ask for it; the Swift capture does not exercise Kotlin code.

## Device look check

Desktop Metal and phone GPUs differ in precision. For shader or precision changes also record a known-good build and the new build on a device:
```sh
adb shell screenrecord --size 540x1200 --time-limit 8 /sdcard/rec.mp4
adb pull /sdcard/rec.mp4
ffmpeg -i rec.mp4 -vf "fps=10,scale=270:-1,tile=6x4" -frames:v 1 grid.png
```
- Same `--size` for all recordings; align on the tap time, not the file start.
- No `drawtext` (local ffmpeg lacks it); label outside ffmpeg.
- Two recordings of the same build already differ: compare against a library of known-good recordings.

## Rules

- Changes to lit shading, blending, culling, depth write or precision change the picture: owner decides, never merge on checksums alone.
- An unavailable check is not a pass: report what was not run (no kbench, no device) explicitly.
- Save revisions, commands and results in `.ignore/reports/`.
