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

- `sk-matgen`, `sk-pack` and the addon's `export/sk_exporter.gd` have `~/Desktop/scenekit` hard-coded for `matc`, `basisu` and the output folder. This checkout is not there: pass `--matc` / `--basisu` explicitly and check where the exporter writes.
- Exporting, Android/iOS materials and app packaging: use the `scenekit-export` skill. Exported `.filamat` are Metal only.
- Consumers read mavenLocal: republish after every Kotlin or Rust change, or the fix "does not work".
- Kotlin uses a Filament fork with extra API (`pipelineCacheFile`, `destroySwapChainKeepingWindow`); do not assume upstream has it.

## Outside the repo

- The Godot addon (`addons/scenekit`: `SK*` nodes, preview, exporter) is not in this repo. It lives in a separate Godot project that is not under git. Its location differs per machine: if you need it and do not know where it is, ask. Back it up before editing.

## Notes

Working notes go to `.ignore/` (`handoff-<topic>.md`, `reports/`, `logs/`): what changed, what was measured with commands and numbers, what was not run. Old handoffs are history; check the code.
