# AGENTS.md

Godot-authored 3D scenes, evaluated by a Rust core (`core/`), rendered with Filament from Kotlin (`scenekit-kotlin/`) and Swift (`scenekit-swift/`). Read `README.md` before changing anything.

## Hard rules

- **Never rebuild `core/target/release/libsk_godot.dylib` in place**: a running Godot editor hot-reloads it. Use `cargo check -p sk-godot` or `CARGO_TARGET_DIR=/tmp/sk-godot-target`. No workspace-wide `cargo build --release`.
- **Never kill the Godot editor.** Export headless with an explicit output dir (README §4).
- **No look changes without the owner.** Precision, blending, culling, depth write, presets, scene edits need a frame comparison and the owner's decision.
- **Proto field numbers are stable.** Removed fields become `reserved <n>;`, new fields get new numbers.
- **Shared state:** the editor, the test phone and `~/.m2` are shared with the owner and other agents. Do not wipe app data or caches; leave the device as you found it. Installing over a store-signed app needs an uninstall: ask first.
- **Commit only when asked.** `[FEAT] Imperative title` / `[CHORE] ...` / `[CI] ...`, one change per commit.

## Conventions not enforced by tooling

- Kotlin: okio (`SceneFolder`) instead of `java.io`; no `Any` in APIs; `suspend`/`Flow` instead of callbacks; periodic diagnostics only behind `RenderSettings.debugLogs`.
- Hot path: no per-frame allocations or copies; upload only on revision change and only `changed_nodes`.
- All Filament and core calls stay on the render lane / render thread, never the main thread.

## Searching

Recursive shell searches may be denied by the permission check; when a call is denied, stop that line and report it instead of retrying another way.

## Proving a change

Use the `scenekit-verify-look` skill (checksums, `sk-pack` verify, frame capture, device check). Performance claims need a release build on a real device; desktop numbers do not predict the phone.

## Pitfalls

- `sk-matgen` and `sk-pack` default to `tools/filament/bin/` of the checkout they were built from; pass `--matc` / `--basisu` when the tools live elsewhere. The addon exporter finds the checkout through `SCENEKIT_ROOT` or the `addons/scenekit` symlink.
- Exporting, Android/iOS materials and app packaging: use the `scenekit-export` skill. Exported `.filamat` are Metal only.
- Consumers read mavenLocal: republish after every Kotlin or Rust change, or the fix "does not work".
- Android uses upstream Filament (`com.google.android.filament`); desktop still gets Filament classes from the Tride fork inside `tridekit-multiplatform`. Upstream has no Java API for a persistent Vulkan pipeline cache.

## Outside the repo

- The Godot addon is in this repo (`scenekit-godot/addons/scenekit`); Godot projects symlink it. The sample Godot project with the scenes is not under git and its location differs per machine: if you need it and do not know where it is, ask. A running editor uses the addon through the symlink, so edits in `scenekit-godot/` reach it live.

## Notes

Working notes go to `.ignore/` (`handoff-<topic>.md`, `reports/`, `logs/`): what changed, what was measured with commands and numbers, what was not run. Old handoffs are history; check the code.
