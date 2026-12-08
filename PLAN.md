# SceneKit v2: Tride-like scenes authored in Godot, one Rust core, Filament in the app

Date: 2026-12-07. Owner decisions are marked (owner). Everything else is my call.

## Intent
Designers build and edit animated logic scenes (hardwork_9.1, busy_onboarding_1.7, busy_6.1, zen_5.1 level) in Godot 4.7 by hand, with no code (owner), from the same building blocks Tride offers. The app plays them on its own Filament renderer and sets parameters (bindings). Formulas typed into fields, as in Tride, are allowed.

## Decisions
- One evaluation core in Rust (owner, option 3). It is loaded into Godot through godot-rust (GDExtension) and into the app through UniFFI. Kotlin only renders with Filament.
- Noise and randomness sit behind an interface. Our own or Perlin noise is fine; random patterns may differ from Tride. Everything else should be near-identical (owner).
- The four existing scenes must be editable in Godot (owner). I rebuild them myself through the Godot editor (godot-ai MCP operations), with no importer, builder scripts or generated .tscn (owner). Values are read from the .trideproject manifests and typed in through the editor.
- Final deliverable (owner): a desktop sample (JVM, :instances:scene-compare) with a scene switcher. Tride original on the left, our scene on the right.
- tride-core (closed native lib, UniFFI Kotlin API) is used only as a test oracle for semantics and per-clone checks. It is never shipped and never used in the Godot preview.

## Architecture
1. Godot addon (addons/scenekit, GDScript): @tool data nodes and resources the designer edits in the inspector. Nodes: SKScene, SKCloner, SKEffector, SKField, SKLSystem, SKDeformer. Resources: SKMaterial (closed node set), SKStateLayer/SKState/SKTransition, SKBinding, SKGraphNode. Plus an exporter (scene.json v2 + assets) and a preview driver. The GDScript contains no evaluation logic.
2. Rust workspace ~/Desktop/scenekit/core:
   - sk-core: parses scene.json v2 and evaluates the bindings graph, state layers, clip sampling, cloners, effectors, fields, deformers and the L-system in one fixed order per tick. Noise sits behind a trait.
   - sk-godot: gdext class SKCore (load json, set param, fire, tick, read outputs). It is used by the addon preview.
   - sk-ffi: UniFFI API for Kotlin (JVM desktop now, Android and iOS later).
3. Kotlin renderer (:instances:scene-compare; later a shared module): Filament meshes (procedural sphere and plane, imported datablocks), instanced clones, lit and unlit materials compiled with matc from the closed node set, lights, IBL, fog, bloom, vignette and ACES.

## Order
- S0: spike. One grid cloner is evaluated in Rust, previewed in Godot through gdext, and drawn by the Kotlin pane through UniFFI. This proves both bindings on Godot 4.7.2 and the JVM.
- S1: semantics spec from the manifests plus oracle probes (exitTime units, pauseWhenExiting, evaluation order, spline interpolation, smooth springs, cloner and effector math). Written to spec/TRIDE-SEMANTICS.md and spec/FORMAT-v2.md.
- S2: core blocks by frequency: cloner grid/radial/select, effectors plain/random/attract/pushApart/curl, fields sphere/linear/random, timelines, state layers, bindings graph. Then the renderer, then materials. L-system last (zen only).
- S3: rebuild busy_6.1 through the editor and compare. Then hardwork, onboarding, zen.
- S4: desktop sample with the switcher and per-scene report (captures, what matches, noise-only differences, gaps).

## References
- reference/tride-projects/<scene>/proj/manifest.json (editable source) and <scene>/*.trd (Tride export, the left pane)
- reference/fable/brief.md, brief2.md, matrix.txt: feature inventory
- tools/filament/bin/matc (compile with -p all -a metal for desktop and -a opengl,vulkan for Android)
- Oracle: :instances:tride-compare (TrideScene.load/tick/listGenerators/generatorModuleTransforms/nodeWorlds)

## Verified facts (2026-12-07)
- S0 spike passed: the Rust core loads in Godot 4.7.2 (godot 0.5.6, api-4-7, Rust 1.99 pin) and in Kotlin through UniFFI 0.33 + JNA 5.17, and the Filament pane draws its instances. The uniffi error field must not be called "message" (it clashes with Throwable.message).
- Guards: subagents cannot run cargo, gradle or java. The main thread runs every build, probe and capture (the user allowed this). Agents end their turn with the commands they need run.
- Oracle probe: :instances:tride-compare:compare -PcompareArgs="probebatch <list>"; a minimal manifest needs at least one state-machine layer with a state and a timeline. Tride's deserializer errors give the real schema (enum variants and field names).
- MCP authoring works, saved to .tscn correctly:
  - node_create Node3D + resource_manage assign script=res://addons/scenekit/<x>.gd
  - node_set_property with nested custom resources: [{"__class__":"SKParameter", ...}]
  - animation_create + add_bezier_track (handles) + add_property_track on script properties and nested resource paths ("S:parameters:0:default_value")
- Format v2 = a subset of Tride manifest v8 with the same names. The core can then run the real Tride manifests for a whole-scene check, separately from the Godot rebuild.

## Status 2026-12-08 ~00:40
- WP-A (generators/effectors/fields): done. 222/276 probes match; every deterministic probe is exact. Noise blocks are statistical by design (random select RNG, noise pattern). Curl intro stagger is not done. See spec/TRIDE-SEMANTICS.md and reference/probes/diff_round5.txt.
- WP-B (materials): sk-matgen done. All 4 scenes compile for desktop, android and validate. Uniforms identical to Tride for 42/42; 27/42 fragment shaders exactly equal, the rest differ only cosmetically. Built into build/materials/.
- WP-C (renderer v2 + switcher + capture2): done. MAE at t=0.2: zen 2.0/3.8/5.1, hardwork 0.34, busy 12.6, onboarding 20.8. The remaining gaps are core-side (timelines/states/bindings not fed yet). Spot semantics: intensity lm/4π, cones are full angles. The hook SceneRenderer.properties waits for core values.
- WP-E (timelines/state machine/bindings): in progress (Opus). Brief: briefs/wpE.md.
- WP-D (Godot addon v2): starting. Brief: briefs/wpD.md.
- Relay: the main thread runs builds. /tmp/sk2/batch_<name>.sh holds the capture runs; mae via /tmp/skwork/mae.py.

## Status 2026-12-08 ~01:50
- WP-E is done: timelines, state machine, bindings graph and bend deformer. 164/166 isolated probes match; all idle scenes match; session states match at every sample, with a few one-tick boundary offsets. Every scene runs < 4 ms/tick in release (busy 3.98 with the curl 0.5% tolerance the owner allowed, since noise patterns may differ).
- Renderer follows TrideKit host code (read via ksrc tridekit-jvm sources). Open items:
  - The spot intensity is a measured manifest/4π instead of candela.
  - zen shows an IBL blue excess (~+9 b).
- Pixels (MAE r/g/b), busy idle: 3.3/1.8/2.4 at 0.2 s, 4.6 at 4 s; busy start at 1 s: 12.8. Hardwork idle ≤ 1.5. Zen ~1.7/2.5/9.3. Onboarding ~22 (WP-G is investigating cloner layouts).
- WP-F (L-system for zen): running. WP-G (onboarding/busy pixel gaps): running.
- WP-D Godot addon v2 is done, 699 headless checks pass. The editor needs a restart (stale GDExtension placeholder + v1 class cache); I asked the user. After the restart: rebuild the scenes via MCP.
- Commits: main thread cannot commit (git-guard); use pr-creator for scenekit local repo + worktree when the user wants.

## Status 2026-12-08 ~03:05
- WP-F L-system is done (456/513 probes, zen frames exact, ~1 ms per update). Also fixed: paused-exit freeze (statemachine) and sk-matgen absent-input defaults taken from Tride runtime values (M_ probes).
- WP-G: onboarding curl above 20000 clones is a global-phase wobble (Tride log). Random effector noise is per cloner slot. The remaining onboarding MAE comes from the random streak draw, which the owner accepted.
- Rebuild by hand through MCP (builder agent, rules in briefs/rebuild.md): busy_6.1 is COMPLETE in res://scenes/busy_6_1.tscn. The export diff vs Tride shows 0 mismatches over 7203 values. Pixel MAE vs Tride is 1-6 (idle/start/work). Hardwork is in progress.
- Addon gap fixes are done: typed condition values, input links, material/pointer graph targets, orphan materials, render snake_case pointer, vec3 tangent merge, node version, contour_points.
- Sample: the right pane is switchable between "Godot export" (build/scenes/godot_<scene>) and "Tride data". capture2 takes src=<folder>.
- Open items:
  - zen pulses are not drawn;
  - zen IBL blue excess;
  - spot intensity is measured (manifest/4π);
  - editor preview needs a Godot editor restart (asked the user);
  - one-tick boundary offsets.
