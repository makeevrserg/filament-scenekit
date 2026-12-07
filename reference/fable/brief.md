# Brainstorm brief: Tride-style scenes authored in Godot, played by our Filament runtime

Source: the four `proj/manifest.json` files plus the `.trd` exports. Counts come from scripts in `/tmp/fable-brainstorm/` (full matrix: `matrix.txt`). Cell order: hardwork / onboarding / busy / zen.

## 1. Feature inventory

| Concept (JSON path) | hw / onb / busy / zen | Notes |
|---|---|---|
| Cloner, grid (`generators[].cloner.distribution.mode`) | 4 / 1 / 2 / 5 | up to 30x30x24 = 21,600 clones (onb `cloner_4`); a 35-40x1x250 "rest" grid in 3 scenes |
| Cloner, radial | 0 / 1 / 5 / 3 | count, radius, plane, start/end, align |
| Cloner, `modules` (clones on L-system symbols) | 0 / 0 / 0 / 1 | zen `finale_seeds` |
| `select` random / iterate | 13 / 9 of 22 | 14 multi-source; per-cloner `seed` |
| L-system (`kind: lsystem`) | 0 / 0 / 0 / 1 | 27 parametric rules (20 conditional, 7 stochastic), `_rnd _age _born _growth _y params.*`, `pens` (ribbon, taper), `modules` (6 meshes), `pulse` emitter |
| Effectors (`effectors[].params.type`) | 13 / 5 / 16 / 18 | random 24, plain 10, attract 9, curl 6, pushApart 3; 10 use a field |
| Fields (`fields[].shape.type`) | 1 / 1 / 5 / 3 | sphere 5, random 4, linear 1; contour curve 3 |
| Deformer | 0 / 0 / 1 / 0 | `bend` |
| Datablocks | 20 / 7 / 14 / 32 | procedural sphere 26, plane 10; imported meshes 37 |
| Materials (`materialOverrides`) | 11 / 6 / 14 / 21 | lit 39, unlit 13; 18 carry a node graph |
| Material graph nodes | 9 types | mix 26, gradient 26, transform 14, image 12, gradient_generator 11, noise 10, color_correction 7, range 5, color 4; slots emissive 15, opacity 11, baseColor 9, bump 1 |
| Bindings and events | 8 / 0 / 8 / 21; events 1 / 1 / 1 / 3 | number 19, bool 8, trigger 7, enum 3. Some are computed by the graph, not set by the app |
| Bindings graph (`bindingsGraph.nodes`) | 57 / 0 / 68 / 69 | property 41, formula 38 (text: `if remap pow clamp lerp`), input 34, range 16, smooth 15, switch 14, math 13, counter 6, threshold 6, value 6, compare 4, result 1 |
| State machine: layers / states / transitions | 9/45/71, 3/3/0, 11/45/54, 9/30/49 | all layers `blendMode: override`; every state has a `clipRef` |
| Conditions (`when[].kind`) | fired 70, comparison 71, expression 10, none 23 | ops: eq, gt, gte |
| `exitTime` | 48 (time 34, percent 14) | 30 are `{time, 100}`; unit unknown |
| `pauseWhenExiting` / `actions` (viewModelChange) / `onEnter` (reportEvent) | 44 / 13 / 1 | |
| `timeSource` (clip scrubbed by a binding) | 0 / 0 / 2 / 3 | `floor(bindings.growth * 2048) / 2048` |
| Timelines / channels / keyframes | 130 / 1174 / 3501 | 30 fps; spline, step, bezier tangents |
| Keyed targets (channels) | node 707, material 232, effectors 74, datablocks 57, generators 41, lights 29, render_settings 20, cameras 13, fields 1 | e.g. `procedural/radius`, `params/noise/evolution`, material node inputs |
| Lights | 5 / 0 / 2 / 4 | point 8, directional 2, spot 1; intensity up to 15,000,000 (photometric units, guess) |
| Render settings | FXAA 4/4, bloom 3/4, vignette 2/4, fog 1/4 | DoF, SSAO, SSR, TAA, MSAA off; ACES 3, ACES_LEGACY 1; colour background 4/4 |

**In all four:** grid cloner, random source select, effectors random/plain/curl with a sphere field, procedural spheres, lit materials with mix/gradient/gradient_generator graphs, layered state machine with looping clips, keyed node, material, effector, datablock and render-setting channels.

**In one scene only:**
- zen: L-system, `modules` cloner, linear field, spot light, custom IBL (`.ktx`), fog, expression conditions, `onEnter`, `rim`, `diffuseTransmission`, `tride_color`.
- busy: random fields, contour curve, bend deformer, `alphaMode: add`, `result` node.
- hardwork: `tride_range`, bump slot.
- onboarding: `transmission`; it has no bindings, lights or transitions.

**In the schema but unused:** `bakedClips`, `dataBindings`, `listeners`, state `propertyValues`, easing (always `ease-out`), effector colour, field `colorRemap`. The L-system fields on every cloner (`premise: "F"`, `values.seed: 1337`) are defaults.

Other findings:

- **The `.trd` does not bake.** It is the same manifest plus compiled Filament materials (`assets/materials/*.filamat`: 4-11 per scene, 20 distinct, 0.9-2.8 MB, 38-93% of each file). Tride evaluates everything at run time.
- **Scenes share a template.** Layers `work_rest_switch` and `rest`, the counter/threshold/switch block and the "rest" cloner recur in 3 scenes; UUIDs repeat across files (19 onboarding-busy, 12 hardwork-busy).
- **zen looks partly machine-authored (guess):** 127 synthetic UUIDs (`5b1a0000-0000-4000-8000-...`), names such as `computed_growth_progress`.
- **Tride already has text expressions:** formula nodes (38), expression conditions (10), `timeSource` (5), L-system rules (27).
- **Some keyed paths are absent from the manifest** (`render_settings/tone_mapping/saturation`, 20 channels; material node inputs left at default). `materialOverrides[].compiled.*.table.params` in the `.trd` lists every input per node.

## 2. Determinism

Seeded or noise-driven:

- **Cloner source choice:** `cloner.seed` with `select: random` (13 cloners, 4/4).
- **Random effector:** `params.noise {scale, evolution, octaves, loopCells}` (24, 4/4). No seed field; its seed source is unknown. `evolution` is keyed (30 channels).
- **Curl effector:** `seed, octaves, roughness, travel, loopPeriod, timeScale, life, laps` (6, 4/4).
- **Random field:** `seed: 123456`, `noise.type: perlin`, 13 noise keys (4, busy).
- **Material noise:** `tride_noise` (10 nodes, hw and busy); its GLSL exists only inside the `.filamat`.
- **L-system:** `_rnd`, stochastic weights (`values.seed: 7`), `pulse.seed` with jitter, `modules` `seed: 31`.

Stateful, not seeded: 15 `smooth` springs (time-step-dependent; one has `steps: 40`) and 6 counters (event-driven). The graph has 9 cycles (property read, math, property write; 1 in hw, 8 in busy) whose semantics are unknown: an override layered on the keyed value, or accumulation.

The graph writes computed bindings back (`ignition`, `growth`, `growth_progress`, `pulse_finale`, `sunset`), and transitions and `timeSource` then read them. Timelines, graph and state machine therefore need one defined evaluation order.

"Identical" is two parities:

1. **Godot preview vs app.** One implementation used on both sides gives this by construction. Two implementations (GDScript and Kotlin) need golden-vector tests and will drift.
2. **Tride vs new.** Needs Tride's exact algorithms, which are not in these files; they would come from TrideKit or from per-scene measurement, as for busy_6.1. Baking does not replace this: scrubbing, springs and keyed effector parameters make the output depend on live inputs.

## 3. Godot authoring per concept

Godot claims are from Godot 4.x in general, not verified against 4.7.

| Concept | Editor-native authoring | Gap, preview caveat |
|---|---|---|
| Timelines | AnimationPlayer: value and Bezier tracks on any exported property, including addon nodes and shader parameters | Tride's `spline` formula is unknown |
| State machine | AnimationTree: one AnimationNodeStateMachine per layer (one tree per layer or a BlendTree, guess), xfade, advance condition or expression, "at end" | No exitTime as time/percent, `pauseWhenExiting`, actions, `onEnter`, `timeSource`, conditions on our bindings. Alternative: addon resource with a GraphEdit dock |
| Cloner | None. Addon `@tool` node with inspector properties, drawn through MultiMesh (one per source mesh) | 21,600 clones per frame in GDScript is probably too slow (guess) |
| Effectors, fields, deformer | None. Addon Node3D types with gizmos; ordered effector list on the cloner, field list on the effector | GPUParticles3D cannot reproduce them deterministically |
| L-system | None. Addon node: grammar text, pens, modules, pulse | Largest item: interpreter plus sweep/ribbon mesher |
| Material graph | VisualShader limited to 9 addon VisualShaderNodeCustom types, or a fixed layered material in the inspector | A free VisualShader cannot be exported; Filament needs `matc` at export or CI |
| Bindings graph | None (no visual scripting in Godot 4). Addon GraphEdit dock, or an inspector list "source, remap, smooth, target" | Godot's Expression syntax differs (no `if(a,b,c)`); keep our own expression language |
| Lights, bloom, fog, tone mapping, vignette, IBL | Light3D, WorldEnvironment for editing values | Viewport pixels will not match Filament (units, bloom, ACES); no native vignette |

Scene tree, mesh import, camera and `.tscn` instancing (for the shared template) are native and need nothing.

## 4. Architecture approaches

**A. Godot-native first.** AnimationTree, AnimationPlayer, VisualShader and MultiMesh are the source of truth; the runtime copies Godot's semantics. Addon nodes cover only cloner, effector, field, L-system and bindings, in GDScript and again in Kotlin.
- For: least editor UI to build; mature editors.
- Against: AnimationTree lacks the features listed in section 3; two implementations of every algorithm; GDScript speed; the viewport is not Filament.

**B. Addon-owned semantics, one shared core.** One native library evaluates bindings graph, state machine, clip sampling, cloners, effectors, fields, noise and the L-system in one defined order. Godot loads it as a GDExtension; the app links the same code. Godot is the authoring shell: tree, inspector, gizmos, AnimationPlayer as keyframe container, two graph docks. The viewport shows core-computed geometry with approximate shading; the existing compare window becomes a live-reload "Preview in Filament".
- For: preview equals app for motion and geometry by construction; noise and L-system written once; native speed for 21,600 clones (guess).
- Against: GDExtension builds for designers' machines; Kotlin/Native needs a C shim for GDExtension (guess), otherwise Rust or C++; more custom editor UI.

**C. Bake in the exporter.** Godot evaluates everything and exports per-clone tracks to a plain player. It breaks every binding-driven behaviour (`timeSource`, springs into `/effectors/curl_8`, keyed effector strength) and explodes at 10,000-21,600 clones. Usable only for static cloners.

**Recommendation: B.** Materials: the closed set of 9 node types compiled by `matc` at export, as Tride does. Build order: cloner + effectors + fields (4/4), then state machine and bindings graph (3/4), L-system last (1/4).

## 5. The one open question

**Must the four existing scenes be reproduced clone-for-clone as in Tride, or is "the same design rebuilt by a designer, same look, different random arrangement" enough?**

- **Clone-for-clone:** B's core must carry Tride-compatible RNG, Perlin, curl and material noise, which are not in the project files. They come from TrideKit or from per-scene measured tables, so the legacy scenes get a separate table-driven path (close to C) and the compare window stays a pixel gate.
- **Same look:** B uses its own documented noise. Only preview-vs-app parity remains, which the shared core gives, and the compare window becomes a visual review tool.
