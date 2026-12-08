# Tride semantics: generators (cloner), effectors, fields

Status 2026-12-07 (round 1 of WP-A): the first oracle batch ran (119 of 163 probes; the failures were schema guesses, see 0.).
Labels: FITTED = formula read off oracle outputs (probe names given), implemented in sk-core, our diff pending;
VERIFIED = sk-probe output matches the oracle within 1e-3 (deterministic) or in statistics (random/curl); GUESS = no oracle data yet,
the listed round-2 probe decides. Section 1 (parameter inventory) is VERIFIED against the four manifests.

## 0. Material
- `.trd` = zip: `manifest.json` (same schema as `proj/manifest.json`, but `scene`, `bindings`, `materialOverrides`, `fonts`, `nodes` differ: compiled/normalised) + `assets/materials/*.filamat` + `assets/textures/*`. VERIFIED (busy_6.1 export unzipped).
- Probe pipeline (written, not run): `reference/probes/tools/mk.py` + `gen_all.py` build 163 minimal manifests in `reference/probes/in/` (derived from busy_6.1, one cloner node + source sphere datablocks + effector/field nodes); the `probe`/`probebatch` modes of `:instances:tride-compare` (Probe.kt, wired in Main.kt) zip a manifest into an in-memory .trd, load it with `TrideScene.load`, tick at 60 Hz (or `dt=`), and write node worlds + per-generator per-module transforms (column-major mat4 per clone) and colours (RGBA16F: R G B value per clone) to `reference/probes/out/<name>.json`. `reference/probes/tools/show.py` prints a probe output per clone.
- Node wiring (VERIFIED from manifests): a cloner is a node `kind: cloner, generator: <generator id>` whose child nodes are the source mesh nodes (`datablock` uid); `generators[].cloner.sources` lists those node uids, `cloner.effectors[]` = `{type:"ref", node:<effector node uid>, enabled}`; an effector is a node `kind: effector, effector: <id>`; `effectors[].fields[]` = `{kind:"field", node:<field node uid>, enabled, opacity, blend, value, color, direction}`; a field is a node `kind: field, field: <id>`. Effector/field node transforms exist and are non-trivial in the scenes (e.g. busy `rest_scale` effector at (-33.3,-3.0,-1.07) under a group; cloner `rest` rotated 34 degrees about X), so the space question below matters.
- Oracle API (tride-core 0.23.0): `generatorModuleTransforms(id, symbol)` (cloner: symbol = datablock uid; column-major mat4 f32 per instance), `generatorModuleColors(id, symbol)` (RGBA16F `R G B value`; white/1 where no effector colours), `nodeWorlds()`, `listGenerators()` (modules[].symbol). The API doc says per-clone colours come from effectors with Color Mode "Fields Color"; every manifest uses `color.mode = "off"`, so colour output is white/1 in all four scenes (VERIFIED by manifest scan: `effectors[].color.mode` has one value, "off"; field `colorRemap.mode` = "none" everywhere).
- Oracle schema (from Tride's deserializer errors in round 1): radial `plane` is one of `xz`, `xy`, `zy`; field shapes have no `space` key (sphere `{type, radius}`, linear `{type, length, axis}`); pushApart `mode` only `fromTarget`; curl params are `mode` (`stream`|`loop`), scale, seed, octaves, roughness, travel, loopPeriod, timeScale, drive, phase, lapsMin, lapsMax, follow, align, alignAxis, life, birthSpread, fadeIn, fadeOut, phaseSpread (no `strength`); effector types are random, plain, step, attract, ref, curl, sound, pushApart (no `lookAtCamera`).
- Not present in any manifest: `lookAtCamera` effector (the task list names it; effector types found are exactly attract, curl, plain, pushApart, random; VERIFIED by scan of all 4 manifests). The scenes need no lookAtCamera. Probe G_lookAtCamera asks the oracle whether the name exists.

## 1. Parameter inventory (VERIFIED, union over the 4 manifests; counts: 47 effector nodes, 10 field nodes, 22 cloners + 1 lsystem)

### Cloner (`generators[kind=cloner].cloner`)
| key | values seen |
|---|---|
| `sources` | list of 1-4 node uids (duplicates allowed, e.g. [A,B,A]) |
| `select` | `"iterate"`, `"random"` |
| `seed` | integers 0..23 (14 distinct) used with random select |
| `effectors[]` | `{type:"ref", node, enabled: bool}` (47 distinct nodes) |
| `distribution.mode` | `grid` (12 cloners), `radial` (9), `modules` (1, zen) |
| grid: `count` [nx,ny,nz], `size` [sx,sy,sz] | counts up to [30,30,24] (21,600 clones), rest grid [40,1,250] / [35..40,1,250]; sizes [0,0,0], [1,1,1], [1,1,2], [2,2,2], [0.34,2.6,0.34], [1.9,2.3,1.9], [13,0,50], [17,0,50] |
| radial: `count`, `radius`, `plane`, `start`, `end`, `align` | count 6..28 (11,12,16,17,28,6,7,9); radius 0.03,0.042,0.055,0.1,1.6,1.7,2.2; plane `xy`,`xz`; start 0 or 32; end 330 or 360; align true/false |
| modules: `generator`, `symbols`, `seed` | zen only: generator `lab_spiralis_lucifera`, symbols [S,E,K], seed 31 |
The generator-level L-system fields on every cloner (`premise: "F"`, `rules: ""`, `growth: 5`, `values.*` with `seed: 1337`, `curve`, `render`) carry the default L-system values in all cloner generators (per reference/fable/brief.md, not re-verified). Probe A_growth_premise decides whether they are inert for cloners; GUESS: inert.

### Effectors (`effectors[]`: `params`, `fields[]`, `clampFields` true/false, `color` {mode "off", blending "mix"})
| type | keys and values seen |
|---|---|
| plain | `strength` {-6.35..1.25: 0,1,0.3,...}, `position` [x,y,z] (15 distinct, e.g. [0,0,0],[0,0.5,0],[0,1.05,0],[0,2,0],[0.2,0.2,0.2],[0.42,0.5,0.42],[0.005,0.004,0.005]), `rotation` [0,0,0] or [180,180,180] (degrees), `scale` -5,-3,-1,-0.2,0,0.4,0.8,0.9,1,1.3 (scalar) |
| random | as plain plus `noise` {`scale` 0.03..5 (10 values: 0.03,0.1,0.2,0.35,0.5,0.55,1,1.5,4.7,5), `evolution` 0 / 0.09 / 0.2267 (keyframed in timelines, 30 channels), `octaves` 1 or 2, `loopCells` 1 or 2}; no seed key |
| attract | `strength` {-20,...}, `point` [0,0,0] or [0,1,0], `target` node uid (7 seen) or absent, `spread` 0 or 0.6 |
| pushApart | `mode: "fromTarget"` (only value), `strength` 9.65 / 1 / -4, `distance` 0.5 (only value), `point` [0,0,0] |
| curl | `mode` `stream` or `fromTarget`, `scale` 1.3.., `seed` 7/10/24, `octaves` 2, `roughness` 0..0.4, `travel` 0..5 (keyframed via bindings graph in busy), `loopPeriod` 5 or 12, `timeScale` -0.1 or -0.02, `drive: "auto"`, `phase: 0`, `lapsMin: 1`, `lapsMax` 3 or 6, `follow: 1`, `align: 1`, `alignAxis: "+y"`, `life` 0.7, `birthSpread: 1`, `fadeIn` 0.12, `fadeOut` 0.26, `phaseSpread: 1`, `strength` (plain values) |
Field refs on effectors: always `blend: "normal"`, `opacity: 1`, `value/color/direction: true`, `enabled: true`; effectors with fields: 10 of 47. Effectors without fields use `fields: []`. `clampFields` true for most, false for 2.

### Fields (`fields[]`: `shape`, `remap`, `clipToShape`, `direction`, `colorRemap`)
- `shape.type`: `sphere` (5), `random` (4, busy only), `linear` (1, zen). `shape.radius` 1.35, 2.2, 6, 20 (sphere); `shape.axis: "x"`, `shape.length: 1`, `shape.space: "field"` (linear/random); random: `randomMode` `noise`/`random`, `seed 123456`, `scale` 0.01/1/100, `relativeScale [100,100,100]`, `animationSpeed 0`, `loopPeriod` 0 or 10, `timeScale 0.01`, `phase 0`, `drive "auto"`, `samplePositionSeed 123456`, `randomizedSamplePositions false`, `noise` {type perlin, octaves 1/5, omega 0.5/1, lacunarity 2/5.6, distortion 1.5, sharpness 8, frequency 1, variance 1, offset 1, gain 2, density 0.7, radius 0.7, softness 0.5}.
- `remap`: `enabled true`, `strength 1`, `invert` false/true, `innerOffset` 0/0.3/0.7, `min` -5/-2/0, `max` 0.85/1/5, `minMaxMode "remap"`, `clampMin/clampMax` false/true, `multiplier` 1 or 2.3, `contour.mode` `none`/`curve`, contour curve: bezier points (x in 0..0.9875, y in -0.9116..1.3111, tangentIn/tangentOut as [dx,dy]); 3 fields use a 3-point or 5-point curve.
- `clipToShape` false/true; `direction` {invert false, length "useValue", scale 1}; `colorRemap.mode` "none".

## 2. Semantics
Conventions (FITTED, every probe): instance matrices are column-major mat4 in the cloner node's local space (the cloner node world is
not applied: A_grid_node_T equals A_grid_3x1x2_2_0_1). Node rotation is a quaternion `[x, y, z, w]`; node world = parent world * T * R * S
(A_grid_node_T worlds). Node `children` are indices into `nodes`; the probe's node list is the manifest order. Colours are `[1,1,1,1]`
per clone when every effector colour mode is `off`.

1. Grid (VERIFIED round 1: A_grid_*): clone (x, y, z) at `index * size / (count - 1) - size / 2` per axis, `0` for an axis with
   count 1; x runs fastest, then y, then z. Size 0 stacks clones (A_grid_2x2x2_0_0_0).
2. Radial (VERIFIED round 1 for xy/xz: A_radial_xy_*, A_radial_xz_*, A_radial_se_0_330/32_330/90_180/0_360, A_radial_count1,
   A_radial_align_node; FITTED round 2: A_radial_se_0_720, A_radial_zy_a1): step = (end - start) / count when |end - start| is
   exactly 360, else (end - start) / (count - 1) (720 degrees over 6 clones steps 144); angle_i = start + step * i (degrees).
   `xy`: position r(cos, sin, 0), align = rotation about +Z by angle. `xz`: r(cos, 0, -sin), about +Y. `zy`: r(0, sin, cos), about +X
   (the align rotation of `zy` does not follow the position: +X by +angle).
3. Select (VERIFIED: A_select_iterate_*; statistics: A_select_random_3x): `iterate` = clone i uses sources[i mod n] (seed ignored).
   `random` = per-clone uniform choice over the source slots; a duplicated source occupies two slots (A_select_random_dup).
   Tride's generator is not reproduced: SplitMix64, xoshiro256++/**, wyrand, PCG32, mulberry32, xorshift32, Java/MSVC LCG,
   ChaCha8/12/20 via rand's seed_from_u64, and fmix/wang/pcg/lowbias hashes of (seed, index) with mod/mul-high/float mappings were
   tried and none matches. Modules are the distinct source datablocks sorted by uid (S_* generator lists).
4. Source node transform (VERIFIED round 2: A_source_t, A_source_trs, A_source_trs_radial, A_source_two_xf; FITTED from the busy
   scene, round-3 probes A_source_group, A_source_outside decide): instance = T(p) R(q) S(s) * X. X = (local transforms from below the lowest common ancestor of cloner and source down to
   the source, translation dropped) * (full local transforms from the source down to the mesh). A_source_outside (VERIFIED round 3):
   the source's own chain counts without translation; A_source_group (round 3): the group's child mesh keeps its translation, scaled
   and rotated by the group (4.5 = 2 + 1.25 * 2 along the radial direction). busy power_core:
   cloner_7's sources are groups (keyed scale 0 on x/y) whose child mesh carries the datablock, so a group source spawns its mesh
   children; power_core_cloner_1's source sits under another cloner and X is taken relative to their common ancestor
   power_core_group (col y-row -0.91/-0.177 matches only that frame). A source group without meshes spawns nothing
   (streaks_cloner_center_1: 11 of 17).
5. Plain effector (VERIFIED round 1: B_plain_pos_*, B_plain_rot_x30/y90/xyz/s0.5, B_plain_all, B_plain_*node_xf, B_order_ab/ba/ac/ca,
   B_effector_ref_disabled; FITTED round 2: B_order_rxry/ryrx/ss/ss_neg/rot_pos, B_plain_radial_*, B_plain_scale_-3): k = strength * w.
   position += k * position (cloner space, never rotated). Rotation: R_clone = EulerXYZ(k * rotation) * R_clone (pre-multiplied, so in
   cloner space; Euler XYZ intrinsic, R = Rx Ry Rz). Several effectors add their Euler angles first and rotate once:
   R = EulerXYZ(sum of k * rotation) * R_clone (B_order_rxry and B_order_ryrx both give Rx Ry). Scale: scale *= max(0, 1 + k * scale) (two effectors multiply: 2 * 2 = 4,
   0.5 * 2 = 1; scale -3 gives 0, not -2).
6. Attract (VERIFIED: D_attract_s*, D_attract_point*, D_attract_target*, D_attract_field): p += (target - p) * min(strength * w, 1).
   `target` node (world translation, brought into cloner space) replaces `point`. `spread` (statistics only, GUESS model): with
   0 < s < 1 every clone gets its own factor; spread 2 makes it binary (0 or 1, about half each), spread 0.6 spreads it over [0, 1]
   with clamped tails (D_attract_s0.5_spread0.6/2). With s = 1 spread has no effect (D_attract_spread0.6).
7. PushApart `fromTarget` (VERIFIED: D_push_*): p += normalize(p - target) * strength * distance * w for every clone; `target`
   node replaces `point` (D_push_target).
8. Random effector (statistics, FITTED): each channel (position x/y/z, rotation x/y/z, scale) is improved-Perlin gradient noise at the
   clone's CURRENT position (after earlier effectors: E_rand_after_plain) in cloner space divided by `noise.scale`. The position-x
   channel sits on the lattice (zero at integer multiples of the scale: E_rand_nscale0.1 is all zero); the other channels are offset.
   displacement = strength * w * position * n, rotation = EulerXYZ(strength * w * rotation * n), scale *= 1 + strength * w * scale * n.
   Octaves: fBm, lacunarity 2, gain 0.5, normalised (E_rand_oct2). Static in time (E_rand_time). evolution 0.5 and 1.0 give the
   evolution-0 pattern (E_rand_evo*), so evolution is periodic with period 0.5; ours moves the sampling point around a circle of
   radius 0.5 cells, one turn per 0.5 evolution (pattern differs, owner OK).
9. Curl (statistics, FITTED; exact for the life cycle): u = frac(birthSpread * r_i + t * timeScale * laps_i / loopPeriod) with drive
   `auto`; drive `manual` uses `phase` instead of time; laps_i integer in [lapsMin, lapsMax]. Alive while u < life; age = u / life;
   scale = smoothstep(age / fadeIn) * smoothstep((1 - age) / fadeOut) * smoothstep(t / 0.3 s) (exact on F_curl_spread0_laps1_dense
   and F_curl_intro). Displacement = follow * (point at arc length travel * u along the stream line - rest) (largest at birth,
   zero at death). phaseSpread does not spread the life cycle (F_curl_birthspread0_dense all clones in step). Field weight w lerps
   the whole effect: w = 0 leaves the clone untouched and alive (F_curl_field: 81/81 alive). At t = 0 a weighted clone has scale 0
   and no displacement (F_curl_field t=0: the 25 clones inside the sphere are zero, the rest exactly 1). The field weight
   scales the end displacement (displacement * w; the arc * w variant was worse on F_big_*). Arc length travel * u (a 0.9 factor
   made F_big_* worse in round 4 and was reverted).
   Clone count (F_count_*): with 81 clones the intro starts together; with more clones Tride staggers the start per clone
   (900: up to 0.55 s in a regular pattern by index; 4096: about 0.5 s; 10000: about 40 % started at 0.5 s, 77 % at 1 s) - NOT
   implemented. With 21600 clones (F_count_21600, busy_onboarding cloner_4) there is no life cycle: every clone alive with scale 1
   from t = 0, displacement along the stream line for arc travel * u over the whole phase range. Implemented as a threshold of 16384
   clones (GUESS between the 10000 and 21600 probes).
   F_curl_mode_loop): no life cycle (every clone alive, scale 1 after the intro), displacement about half of `stream`; ours moves
   along the stream line to travel * life / 2 and back once per lap. The busy_onboarding curl cloner shows non-zero scale at t = 0
   in the scene (S_* run) although the probes start at 0; S_onb_curl (round 3) isolates it.
10. Fields (FITTED round 2, C_* exact): sampled at the clone's current world position mapped into the field node's local space.
   Sphere: 1 - d / radius clamped, innerOffset = solid fraction (C_sphere_r*, inner*). Linear: clamp(axis / length + 0.5) (C_linear_*).
   Remap order: v -> contour curve -> invert (1 - v) -> out = min + v * strength * (max - min) -> clampMin/clampMax to [min, max]
   -> * multiplier (C_sphere_min-2_max1*, C_sphere_contour_*, C_sphere_min-2_max1_mult2_s0.5). Contour: cubic bezier solved for x;
   a missing handle gets the slope (y_next - y_prev) / (x_next - x_prev) with length span / 3; a segment starting at a `linear` point is
   a straight line (C_sphere_contour5). clipToShape: outside the sphere the field is skipped; no effect on linear (C_linear_clipToShape).
   A field ref with `value: false` still counts as a field but adds nothing (weight 0: C_field_value_false); a disabled ref is
   dropped (weight 1 if none left: C_field_disabled). Blend: normal lerp(w, v, opacity) from w = 0, add, multiply, max, min, subtract
   (C_multi_*). clampFields clamps the blended weight to [0, 1].
   Random field `noise` (statistics): v = 0.5 + 0.5 * fBm(p * relativeScale / scale) with gain `omega`, `lacunarity`, `octaves`
   (C_noise_scale*, C_noise_line all zero on the lattice); octaves are independent (sd 0.131 / sqrt(octaves) with omega 1:
   C_noise_octaves3/5), so octaves above the first are shifted off the lattice; animation offsets the noise by
   t * animationSpeed * timeScale (timeScale default 0.01; C_noise_anim drifts slowly). `random`: uniform per clone index, static
   (C_random_random_clonernode equals the base). Neither generator is Tride's.
11. Colour output: white / value 1 in all four scenes (VERIFIED by manifest scan).
12. Timelines, state machine, bindings graph: see section 4 (WP-E).
13. Deformer bend (busy only): not probed (needs `deformedMesh`).

## 3. Probes and how to run
Generator: `python3 -I reference/probes/tools/gen_all.py` writes `reference/probes/in/<name>.json`, `batch_all.txt` (every probe) and
`batch_new.txt` (probes without an oracle output). `batch_scenes.txt` runs the four scene manifests at t = 0 (base = their .trd).
Oracle: `GRADLE_OPTS=-Dorg.gradle.unsafe.isolated-projects=false ./gradlew :instances:tride-compare:compare -PcompareArgs="probebatch <batch>"`
from the tride-blender-compare worktree. Ours: `core/target/release/sk-probe --batch <batch> <out_dir>`.
Compare: `python3 -I reference/probes/tools/diff.py --all <our_out_dir> reference/probes/out [prefix...]` (one row per probe; exact
tolerance 1e-3; random/curl/random-select compared by alive count, mean scale, mean and spread of the displacement, module counts,
relative tolerance 0.2), or `diff.py <ours.json> <tride.json>` for per-module, per-sample detail.

## 4. Timelines, state machine, bindings graph (WP-E; round E1 oracle run 2026-12-08, fits in sk-core, our re-diff pending)
Labels as above, plus STRINGS = a name read from the strings of Tride's native library
(`~/Library/Caches/tridekit/*/libtride-desktop.dylib`, `strings`), ENUM = the variant list Tride's loader printed for an invalid value
(Z_* probes, `reference/probes/log_e1.txt`). FITTED here = read off the E1 oracle outputs and implemented; it becomes VERIFIED when
our re-run matches (round E2).
Probe generator: `reference/probes/tools/gen_e.py` (inputs in `reference/probes/in_e/`, batches `batch_e1.txt`, `batch_e2.txt`,
`batch_e1_scenes.txt`, `batch_e_smoke.txt`); compare with `reference/probes/tools/diff_e.py`. Every E probe declares bindings `go go2 rst`
(trigger), `flag flag2` (bool), `num` (number), `mode` (enum interval/simple/off), `o1..o16` (number) and `ob1..ob4` (bool); needles are
group nodes `needle0..3` at the origin (node world [12] = translation x). Probe spec additions (Probe.kt and sk-probe alike):
`act=<t>/set/<id>/<number|bool|enum>/<v>` and `act=<t>/fire/<id>` (applied after the sample at t, consumed by the next tick),
`noinst=1`; ticks stop at sample and action times (0.01 ms tolerance). Outputs per sample: `bindings` (getBinding), `states` (current
state per layer), `props` (last value per mutated pointer); per run: `layers`, `events`, `changes` (layer state changes) and
`diagnostics`, with tick indices.

### 4.1 Inventory (VERIFIED by manifest scan, 4 scenes)
- Timelines 130 (fps 30; loopMode loop 116, oneShot 14), channels 1174 (valueKind number 1094, vec3 40, color 26, bool 14), keys 3501.
  Key `interpolation`: absent 1655, `spline` 1831, `step` 15; `tangentMode: custom` on 399 keys (with `tangentIn`/`tangentOut`
  `{dt, dv}`, `dv` a vector for vec3 channels), `broken: true` on 156. Colour values are `{r, g, b}`.
- Keyed targets: `/node/<uid>` (`translation.x`, `rotation.y` (radians, GUESS), `scale.z`, `visible`), `/materialOverrides/<id>`
  (`emissiveStrength`, `emissive`, `nodes/<node>/inputs/<input>`), `/effectors/<id>/params/...`, `/datablocks/<uid>/procedural/...`,
  `/generators/<id>/...`, `/lights/<id>/intensity|innerConeAngle|outerConeAngle`, `/cameras/<id>/aperture|yfov`,
  `/render_settings` + `tone_mapping/saturation`, `/fields/<id>/remap/max`.
- State machine: 32 layers (all `blendMode: override`, weight 1), 123 states (speed 0..3, loopMode loop 84 / oneShot 39; `timeSource`
  expressions on 5, `onEnter` reportEvent on 1), 174 transitions: `when` kinds fired 70, comparison 71 (ops eq 54, gte 10, gt 7),
  expression 10, empty 23; `exitTime` on 48 (`{time, 100}` 30, `{time, 0}` 4, `{percent, 1}` 11, `{percent, 0}` 2, `{percent, 0.5}` 1);
  `durationMs` 0..4000; `interpolation` linear 104 / cubic 70; `easing` always `ease-out`; `priority` always 0; `pauseWhenExiting` true
  on 44; `actions` viewModelChange on 13.
- Bindings graph node types used: property 41, formula 38, input 34, range 16, smooth 15, switch 14, math 13, counter 6, threshold 6,
  value 6, compare 4, result 1. Property ports on nodes: `scale` (scalar), `scale/0..2`, `translation/2`, `rotation/y`.
- STRINGS: node types also `mix steps toggle split angles_to_rotation rotation_to_angles text_format sound_probe length component
  luminance parse_number`; math ops `add sub mul div min max abs pow`; compare ops `lt gt le ge`; smooth modes `tween spring stepped`
  (params stiffness, damping, mass, steps, seconds; "Unknown Smooth mode ... it jumps"); threshold "turns a number On at 0.5 and above";
  expression builtins `if remap pow clamp lerp sqrt abs floor min max mod smoothstep sin cos rand`, constants `pi tau e phi`, operators
  `unary - ! + - * / == != < > <= >= && ||` (short-circuit); condition ops `eq ne lt lte gt gte`; loop modes `loop oneShot pingPong`;
  blend modes `override additive`; easing may be an object `{x1, y1, x2, y2}`; actions `viewModelChange reportEvent fireTrigger`;
  states also carry `onExit`, `compositeChildren`. Loader messages: "A value cannot depend on itself" (graph loops are rejected, so the
  property read port of a written property must read the value before the graph writes it), "The state machine reads this input before
  the frame's properties are known. Feed it from inputs and sounds only" (computed inputs feed the state machine in the same tick).

### 4.2 Clock and per-tick order (FITTED: G_smooth_dt5/dt50/ticks, P_*, T_step, X_exit*, G_order)
- Tride simulates at a fixed 60 Hz. A host `tick(dt_ms)` adds trunc(dt_ms * 1e6) ns to an accumulator and runs as many 1/60 s steps
  as fit (16666666 ns per 1000/60 ms tick counts as one step); at dt 5 ms a step runs every 3-4 ticks, at dt 50 ms three steps run
  per tick; a tick too short for a step (or the first `tick(0)`) still runs one zero-length step (inputs, transitions: X_exit_time_0
  fires on tick 0; sk-core counts a step when the accumulator is within 1 % of it, since probe boundaries shave ~300 ns off a tick).
  Host writes and triggers land on the LAST step of the tick (G_smooth_dt50: one spring step with the new target in the tick
  of the write, 0.1667, then three per tick). Clip and state clocks accumulate 1000/60 ms per step in f64 milliseconds; the rounding of
  that sum decides key and loop boundaries (60 steps = 999.9999999999991 ms: a step key at 1 s still holds; 120 steps =
  2000.0000000000034 ms: a 2 s loop has wrapped). sk-core: `Scene::tick_ms` with the same accumulator and step.
- One step: inputs (last step only), graph pre-phase (computed bindings, stateful nodes with dt = 1/60 s), per layer: advance the
  state clock (dt * speed) and the crossfade, then test transitions with the advanced clock. After the steps: pose, graph
  post-phase (property writes), node worlds, generators. A binding write moves a graph output, a transition and a timeSource clip in
  the same tick (G_order).
- Each state's clip clock is its own accumulator: + dt * speed per step, a loop subtracts the duration when it reaches it (so
  boundary rounding depends on the wrap history: P_tl_loop wraps at ticks 120/240/360 while a 3 s loop has not reached 6 s at tick
  360), oneShot stops at the duration, pingPong subtracts twice the duration; a negative speed stops at 0 (P_speed_-1 stays 0).
- Rest pose (FITTED: X_rest_vs_hold, X_rest_second_state, busy streaks_around_group, L_unkeyed_*): every tick starts from the rest
  pose and layers write what their current state keys. The rest pose starts as the manifest values overwritten by the initial states'
  clips at time 0; when a state is left, every channel its clip keys is reset to that clip's value at time 0 (X_rest_second_state: a
  ramp 1 -> 3 left at 1.4 shows 1 afterwards; a ramp 0 -> 1 left at 0.5 shows 0). The reset samples the clip at time 0 even when the
  state is driven by a timeSource (zen Linear Field 3 drops to 0 when plant enters `pause`). During a crossfade a channel only the
  source keys is blended from the source value to that reset value with the fade weight (busy particle_red y after start); a channel
  only the destination keys takes the destination value at once. Graph property writes are a per-tick overlay; the property node's read port returns
  the pose value without the graph write (G_cycle_*: no accumulation).
- Layers: later layers override earlier ones channel by channel; `weight` and `blendMode: additive` change nothing (L_weight_0.5,
  L_weight_0, L_additive*, L_both_half all equal plain override).

### 4.3 Keys (FITTED: T_*)
ENUM: interpolation `linear spline step`, tangentMode `auto custom`, valueKind `number bool vec3 quat color enum trigger image string`.
A segment uses its start key's interpolation. Absent interpolation = linear (T_none, T_custom_none ignore tangents). `step` holds
the start value. `spline` is a cubic Bezier in (time, value): handles are the start key's `tangentOut` and the end key's `tangentIn`
(`dt` s, `dv` value); a missing handle is automatic (never mirrored from the other side, `broken` irrelevant: T_custom_in_only) with
Catmull-Rom slope (v[i+1] - v[i-1]) / (t[i+1] - t[i-1]), flat at the first and last key, length span / 3 (T_spline, T_spline_uneven,
T_spline_two exact). A handle longer than the segment has its `dt` clamped to the span and keeps its `dv` (T_custom_long). Colours
are RGBA with alpha 1. Mutation pointers equal `<target>/<property>` of the channel (T_props: `/materialOverrides/<id>/emissive`,
`/render_settings/tone_mapping/saturation`, `/cameras/camera_1/yfov`, `/effectors/e1/params/position/1`, `/lights/light_1/intensity`).

### 4.4 Playback (FITTED: P_*, X_timesource*)
ENUM: loopMode `loop oneShot pingPong`. The STATE's loopMode governs; the timeline's loopMode is ignored (P_tl_*_st_*). Clip time =
state clock wrapped over the timeline duration (loop: modulo, oneShot: clamp, pingPong: triangle); speed scales the clock (speed 0
freezes, -1 runs backwards and wraps). timeSource (ENUM kind `clock expression`): clip time = clamp(value * duration, 0, duration),
whatever the loop mode or speed (X_timesource: 1.5 gives the end, -0.25 the start).

### 4.5 Transitions (FITTED: X_*)
ENUM: condition kind `comparison fired expression`, op `eq ne lt lte gt gte`, exitTime kind `time percent`, interpolation
`linear cubic hold`, actions `viewModelChange reportEvent fireTrigger dragValue pointerValue pointerWorld dragAngle`; `easing` must be
a string (an object fails to load) and has no effect.
- A transition with an exitTime cannot fire while the layer is crossfading; one without exitTime can (zen fireflies: pause false at
  tick 421 during a 3 s fade fires at 482, one tick after the fade; hardwork smoke 302; X_interrupt fires mid-fade; FITTED). When a transition fires on its exit time the new state's clock starts at the overshoot (local - exit
  time: X_overshoot_time990 10 ms, time975 8.33 ms, percent 0.49 3.33 ms, busy rest layer 16.67 ms; FITTED); transitions on
  percent >= 1 / clip end and triggered transitions start at 0 (X_overshoot_end_speed). An exitTime transition becomes possible on
  the step the crossfade ends (X_fade_block_exit, X_fade_block_exit_cond: tick 92 for a 1 s fade from tick 31), and a trigger fired
  during the fade is kept until then (X_fade_trigger_during).
- Exit time values are f32 seconds (`value / 1000` in f32: 100 ms = 100.0000015 ms, so 6 steps of 16.67 ms do not reach it:
  X_exit_time_100 fires on tick 7); clip durations are `f32 duration * 1000` ms (a 0.05 s clip is 50.0 ms).
- Exit at clip end (`percent` exactly 1, or no conditions and no exitTime) fires on the step the clip wraps (or a oneShot is at its
  end) and the conditions hold. If that step falls inside a crossfade and the conditions hold then, the transition fires on the first
  step after the fade (hardwork meteor state_2 -> state_3 at tick 482); if the conditions only become true later, it waits for the
  next wrap (hardwork session: state_3 -> state_4 never fires before exit). A `percent` other than 1 is a plain threshold
  (`percent 50` never fires on a loop: X_exit_percent_50).
- Exit thresholds of 0 (`time 0`, `percent 0`) are not held back by a crossfade (busy streaks_center state_3 -> state_2 and hardwork
  smoke state_3 -> state_1 fire mid-fade at tick 421); positive thresholds wait for the fade to end.
- Exit time ENDS: `percent == 1` fires when the clip reaches its end or wraps (X_exit2_percent_1_*); a `time` or
  `percent` threshold at or beyond the clip duration never fires on a loop (X_exit2_time_2000_ramp2_loop, X_exit_time_100_short); a
  smaller threshold fires when the local time reaches it or wraps past it in this step (X_exit2_percent_0.999). No conditions and no
  exitTime = exit at clip end (X_none_noexit_*).
- The first transition in list order whose exit time is reached and whose conditions hold fires (X_order). One transition per layer
  per tick: a zero-duration chain does not continue in the same tick, and a transition without conditions and without exitTime did
  not fire within 0.1 s (X_chain_zero, X_none_noexit; sk-core treats it as exit at clip end, GUESS, probe X_none_noexit_* in E2).
- exitTime is measured on the clip-local time (wrapped by the loop mode): `time` in milliseconds (a 100 ms exit on a 50 ms loop never
  fires), `percent` as a fraction of the duration; percent 1 fires on the tick the clip reaches its end (tick 120 of a 2 s clip,
  where the ns clock is 1.99999992 s; sk-core: local >= duration - 1e-4, FITTED on one point).
- A trigger fired before the exit time is remembered until the exit time (X_exit_latched: go at 0.2 s, fires at 1.0 s); comparison
  and expression conditions are tested at the exit time only (X_latch_cond_drop: flag true then false before the exit never fires).
  Without an exit time nothing is remembered (X_cmp_and), and nothing carries over to the next state (X_latch_cross).
- On the transition tick the new state's clock is 0 and the crossfade has elapsed 0; both advance from the next tick
  (X_dest_clock, X_fade_linear_*). The source state keeps running during the fade unless pauseWhenExiting, which freezes it at its
  clock of the transition tick (X_pause_*). Fade weight: `linear` = elapsed / duration, `cubic` = cubic-bezier(0.42, 0, 0.58, 1)
  (ease-in-out) for every easing value (X_fade_cubic_* all equal). Only channels the destination keys are written during a fade: a
  channel both states key is lerped, a destination-only channel jumps to its value, a source-only channel keeps its last value
  (L_unkeyed_crossfade). A transition during a fade fades from a frozen snapshot of the layer's output (X_interrupt, X_fade_back).
- A looping source that leaves on its clip-end wrap with pauseWhenExiting is frozen at the clip END value, not at the wrapped clock
  (X_endpause_loop/cubic/percent1/once VERIFIED; zen camera following -> arc). A running source keeps looping (X_endrun_loop).
- Actions run when the transition fires and are visible to later transitions in the next tick at the latest (X_action_then_cond).
  onEnter reportEvent fires on entering, also for the initial state on the first tick (X_onenter*).

### 4.6 Bindings graph nodes (FITTED: G_*)
ENUM node types: `input property value result math range clamp steps mix compare switch smooth time toggle counter split join
angles_to_rotation rotation_to_angles text_format sound_probe length component luminance threshold parse_number formula`.
- formula: variables resolve only through `links` named `bindings.<id>`; an unlinked `bindings.x` is an UNKNOWN_IDENTIFIER diagnostic
  and the computed binding falls back to its declared default; so does any evaluation error or non-finite result (sqrt of a
  negative, mod by 0, 1 / 0, arity mismatch: G_fn_*; zen `sunset` returns to its default 0.35 when pow() of a negative number is NaN).
  An unknown function fails the whole load: `ceil round fract sign exp log tan atan2 smootherstep saturate` are unknown, `rand` works
  only in generator formulas, `%` and `^` are not operators (G_fn_*, G_formula_b); `step(edge, x)` exists. `min`/`max` take exactly 2
  arguments. `clamp(x, lo, hi)` = x < lo ? lo : (x > hi ? hi : x) (reversed bounds give lo below lo). `remap` with inMin = inMax gives
  outMax when x >= inMin, else outMin. `remap` clamps
  to the output range (remap(-0.5, 0, 2, 10, 20) = 10); `mod` is floored (mod(-0.5, 0.4) = 0.3); `if`, `pow`, `clamp`, `lerp`,
  `floor`, `min`, `max`, `abs`, `sqrt`, `smoothstep`, `sin`, `cos`, constants and operators match (G_formula_a, G_formula_c,
  G_formula_bool).
- range clamps by default (inMin 0, inMax 1, outMin 0, outMax 1); math default op add; mix clamps t; compare default op eq (a = 1.5,
  b = 1 gives false; 1.0 gives true); threshold default 0.5, value >= threshold; switch condition ? on : off.
- counter: +1 on each tick its count pin fires; a count and a reset in the same tick give 0 (count, then reset).
- smooth: `spring` = one semi-implicit Euler step per tick with the tick dt, starting on the tick the target changes:
  v += (k (target - x) - c v) / m * dt; x += v * dt (exact on 5 parameter sets, G_smooth_ticks; `duration` and `steps` of a spring
  change nothing). `tween` and no mode: linear from the current value to a new target over `duration` s (default 0.3; `seconds` is not
  a parameter), counting the tick of the change. `stepped`: the tween progress floored to `steps` levels. The first evaluation starts
  at the target.
- Known residuals (not fitted): a transition or loop wrap that falls exactly on a step boundary (clip duration a multiple of
  1/60 s) is occasionally one tick off (busy idle `random_9` evolution at 5 s, zen finale burst 853 vs 854, busy streaks_around
  669 vs 668); Tride's clock sum differs from the f64 sum of 1000/60 ms at a few such points and no tested accumulation rule fits
  all of them.
- `steps` and `toggle` nodes gave 0 / false with the pins tried (port names unknown; unused in the scenes).

## 5. Deformers (bend; FITTED on 31 BD_* probes, vertex error < 5e-5; sk-core port pending its own diff)
Probe: `reference/probes/tools/gen_bend.py` -> `batch_bend.txt`; Probe.kt `deformed=1` dumps `deformedMesh(uid).positions` per
deformed node and `meshes=<datablock>` the undeformed `datablockMesh` positions; `diff_bend.py` compares. A deformer is a node
`kind: deformer, deformer: <id>` that is a child of a mesh node; it bends that mesh in the mesh's local space; `deformers[]` entries
`{id, enabled, params: {type: bend, size, alignment, mode, strength, angle, keepLength, origin}}`. ENUM: alignment `auto posX negX posY
negY posZ negZ`, mode `withinBox limited unlimited`, origin `bottom centerC centerS top`.
- Vertices go into the deformer node's frame (inverse of its TRS relative to the mesh), are bent, and come back (BD_def_t/r/s).
- Bend axis is the deformer's local Y; the bend plane direction is +X rotated by `angle` degrees about Y towards -Z
  (x_b = x cos a - z sin a); `strength` is the total bend angle theta in degrees over the length L = size.y. `alignment` changed
  nothing in tride-core 0.23 (all six values give the posY result).
- Origin bottom: y0 = -L/2, h = y - y0; top: y0 = +L/2, h = y0 - y (mirrored). limited clamps h to [0, L] and continues the part
  beyond along the end tangent; unlimited does not clamp; withinBox leaves vertices with |y| > L/2 untouched.
- Radius R = L / theta (keepLength) or L / theta + size.x / 2 (keepLength false: the +X edge keeps its length).
  phi = h_c / L * theta; x' = R - (R - x_b) cos phi + (h - h_c) sin phi; y' = y0 + ((R - x_b) sin phi + (h - h_c) cos phi)
  (times -1 for top); z_b unchanged.
- centerC: y0 = 0, clamp to [-L/2, L/2], both halves bend towards +X (C shape; BD_origin_centerC, BD_centerC_unlimited).
  centerS: point-symmetric S shape: the half y >= 0 bends like bottom-origin with y0 = 0 and clamp [0, L/2]; the half y < 0 is the
  same map applied to (-x, -y) and negated (BD_origin_centerS, BD_centerS_limited_small: error < 6e-6 in the Python fit).
- sk-core port VERIFIED: sk-probe `deformbase=` bends Tride's own undeformed vertices; 35 of 36 BD_ probes within 2e-5 before the
  centerS fix (BD_disabled: neither side deforms).
- busy bend_1 (strength 1139, size 8, bottom, limited, radius 2 sphere) coils the sphere about 3 turns: VERIFIED by BD_busy and
  BD_busy_xf against the model.
- sk-core: `Scene::deformed_nodes()` and `Scene::deform_mesh(node_uid, positions, normals)` (mesh-local xyz triples; normals rotated
  by phi with the inverse-transpose stretch) so the renderer deforms on the CPU once per change.

## 6. L-system (WP-F; oracle rounds L1-L3 2026-12-08, 513 probes)
Labels as above. VERIFIED = `sk-probe` output equals the oracle within 1e-3 (`diff_l.py`); FITTED = read off oracle data, implemented,
not yet re-diffed; STAT = random by design (owner: patterns may differ), compared by counts only.
Probes: `reference/probes/tools/gen_l.py` writes `in_l/` and `batch_l1.txt` (469), `batch_l2.txt` (37), `batch_l3.txt` (8). Probe.kt
`lsys=1` dumps `generatorFrames` + `generatorFlow` per sample, `lsys=2` adds `generatedGeometry`; sk-probe takes the same keys.
Compare: `python3 -I reference/probes/tools/diff_l.py <ours_dir> reference/probes/out L_T_ L_W_ L_G_ L_V_ L_C_ L_R_ L_P_ L_MC_ L_Z_ L2_ L3_`.
Timing: `core/target/release/sk-probe --bench <manifest> <growth_from> <growth_to> <steps>`. Code: `core/sk-core/src/lsystem/`.

### 6.1 Turtle (VERIFIED: L_T_*, L_W_* sweep of every printable character, L2_trop_*, L3_trop_*)
- Start frame H = +Y, L = -X, U = +Z (L = U x H) at the origin of the L-system node; frames and module matrices are node-local.
- `+`/`-` rotate about U by +/-a, `&`/`^` about L by +/-a, `\`/`/` about H by +/-a (right-handed); default a = values.angle.
  `|` 180 about U, `*` 180 about H (arguments ignored). `$` sets L = norm(Y x H), U = H x L (`$(x)` differs, unused, not matched).
- `F`,`G` step drawing, `H` half step drawing, `f`/`h` the same without drawing (a non-drawing move ends the path); default length
  values.move. `M(x,y,z)`/`m` offset x L + y H + z U; `P(x,y,z)`/`p` move to the node-local point; `R`/`r` back to the state at
  the start of the current branch.
- `"`/`_` multiply/divide the step, `!`/`?` the width, `;` multiplies the angle (argument, else move/scale/angleMultiplier).
  `%` cuts the rest of the branch; an unmatched `]` is ignored. `:` `@` and other characters are not commands.
- `T(x)`: H' = norm(H + tropism x (0,-1,0)); U' = norm(U - (U.H')H'), L' = U' x H' (the minimal-rotation variant is off by up to 0.08
  on zen frames). No automatic tropism on `F`.
- Modules: matrix columns (-L, H, U) times the module scale; scale = turtle width (relative, values.scale does not apply), `S(s)`
  uniform, `S(x,y,z)` per axis; `align: world` drops the rotation.

### 6.2 Derivation and growth (VERIFIED: L_G_*, L_V_*, L2_grow_*, all L_Z_det frames)
- Generations = ceil(growth). Item level = the generation that created it (premise 0); the first successor module with the
  predecessor's symbol keeps the predecessor's level (`F=FF` at growth 2.5 draws 4 + 4 x 0.5 = 6).
- `_born` = clamp(growth - level + 1, 0, 1) (premise 1), `_age` = max(0, growth - level), `_level`, `_growth`, `_index`/`_total`
  (position in / length of the final string), `_x _y _z` and `_length` (turtle position / path distance), `_move _scale _rotate`
  (values), `params.<name>`; `random` = `_rnd`. Arguments are evaluated when the turtle reaches them; rule conditions see the final
  `_growth` with `_age` = 0 and `_y` = 0.
- `growMove` scales every step by `_born`, `growAngle` every turn and `T` by `_born`, `growScale` raises a width multiplier to
  `_born` and scales modules by `_born` (the zen grammar divides by `max(_born, 0.001)` to undo growMove).
- Rules: the first rule whose condition holds; a weighted first match picks among all matching weighted rules by weight.
- `_rnd` is one value per rule application, stable while growth grows, 0 in the premise (STAT: Tride values look uniform in
  [-1, 1]; ours hash). Stochastic choices STAT.
- sk-core caches the derived string per generation count and extends it by one generation when growth crosses an integer;
  conditions or rewritten-module arguments that read dynamic builtins or params add those to the cache key.

### 6.3 Paths, curves, tube (VERIFIED: L_C_*, L2_zero_*, L2_branch_*, L3_tube_*; FITTED: taper by reach, vertical threshold 0.9)
- The trunk path runs through branch points; a branch path starts at the branch point on its first drawing step. Each point keeps
  the turtle width and U at its creation and the path distance.
- Curve: `subdivisions` samples per segment; 1 means no smoothing. `catmull_rom` = cardinal Hermite, m_i = (1 - tension)
  (P[i+1] - P[i-1]) with clamped ends; `bspline` = uniform cubic with reflected end points (interpolates both ends). Width and
  distance are interpolated linearly; uv v = sampled arc length / path length.
- Ring radius = width x values.scale / 2 x taper(distance / trunk reach) (taper is tree-relative, not per path: zen ring 1 = 1.2).
- Ring frame: axis_k = forward difference of samples (last backward); U0 = norm(Y x T0), or norm(X x T0) when |T0.y| > 0.9;
  U is transported by `from_to(T[k-1], T[k])` (skipped across a zero axis), L = U x T; vertex dir = -U cos t + L sin t,
  t = 2 pi k / radial, no seam duplicate, uv (k / radial, v). Zero-length axes give L = 0 (Tride draws them that way).
- Indices per quad (a, b1, b, a, a1, b1); flat caps: centre plus ring copy, normal -/+axis, uv 0.5 + 0.5 (cos, sin).
  Round caps NOT matched (unused). `render.start/end/offset` trim by arc fraction (FITTED on L_C_sweep_start_end/offset).
- `lines` mode emits the sampled polylines (trunk and pens); `none` emits nothing. Groups: trunk first (render.material), then one
  per pen (Tride omits groups when the recipe has no pens).

### 6.4 Ribbon pens (VERIFIED: L_R_*, L2_pen_*, L3_pen_*; FITTED: ruffle rows rule, lift along the folded normal)
- A pen letter switches the branch's drawing into that pen; nested branches inherit it; pen paths draw only the ribbon.
- Row frame: across = norm(U_point x T), lift axis = T x across (U_point interpolated between path points).
- Columns c (odd 3-15), s = (1 - 2 j/(c-1)) hw, hw = pen.width x values.scale x width x pen.taper(v) / 2; v = (distance from the
  pen start) / (distance to this path's tip). Position = across (s cos f - lift sin f sign s) + liftAxis (|s| sin f + lift cos f),
  lift = amplitude x hw x (s/hw)^2 x sin(2 pi waves v + phase deg) on the +across half (s > 0) and sin(2 pi waves v) on the other
  half (phase = offset between the two edges; VERIFIED on every row of L_R_ruffle).
- Two vertex sets per row (front then back), front faces (a, a+1, b+1),(a, b+1, b), back reversed; normals from central
  differences across columns and rows (one-sided at the edges), back = -front; uv (j/(c-1), v).
- Rows per segment = subdivisions x ceil(share x 8 x waves / subdivisions) when the ruffle is on (share = segment length / path
  length). APPROXIMATE: it reproduces the long zen leaf segments (8 rows) and the sub-1 probes, but Tride's zen leaves place rows on a
  1/48 v grid with 2 or 4 rows per equal segment, and exact float ties (catmull subdivisions 2, share x 24 = 2) differ; zen pen row
  counts are within 1-3 %. Ribbon normals at zero-length rows differ (normals only).

### 6.5 Modules cloner, pulse (VERIFIED: L_MC_* placement; STAT: subset choice, L_P_*)
- `distribution.mode: modules`: frames of the listed symbols in string order; `count` of them (all when fewer). Placement =
  inverse(cloner world) x L-system node world x frame matrix, then the source orientation like any cloner. Which `count` frames
  are taken is random (STAT).
- Pulse: one at emit start, then every 1/rate x (1 +/- rateJitter); head = speed x (1 +/- speedJitter) x age; dropped when
  head > reach + length + tail or above capacity; rows `head, route, 0, 1, rgb x intensity, 0` oldest first; no table when
  enabled or emit is false. sk-core computes the table (`Scene::lsystem(id).pulses()`, FFI `lsystem_pulses`); the renderer does
  not draw pulses yet (needs the flow attribute and material).

### 6.6 Results (2026-12-08)
- `diff_l.py`: 456 of 513 probes match. The rest are STAT (stochastic rules, `_rnd`, modules-cloner subset, pulse jitter/boundary
  ticks) or listed above (ruffle row counts, zero-length ribbon normals, round caps, `$(x)`). Zen derandomised frames match exactly at
  growth 1.84-25 and with wilt/bloom; zen trunk index counts are identical; zen growth 25 geometry max vertex error 0.012.
- Real zen session (L3_zen_session): growth from the state machine equals Tride to 1e-7 at every sample; B/E/S module counts equal;
  `finale_seeds` places 28 clones as in Tride.
- `sk-probe --bench` zen growth 1.84 -> 25 in 600 updates: mean 1.04 ms, worst 1.52 ms per L-system update (incremental derivation);
  the rest of the zen scene costs about 1 ms per tick.

### 6.7 Material node defaults (VERIFIED from `TrideScene.materialGraphValues`, Probe.kt `matvals=1`, out/M_*.json, 4 scenes)
An absent node input takes: mix.mix 0.5, gradient_generator.polygonSides 6 and gamma 2.2, noise.octaves 5, range.input 0.5 (x3),
range.levels 8; every other absent input matches the sk-matgen table. Unresolved: hardwork material_7_2/material_8 report
emissiveStrength 0 and range.outputMax 0 although material_8's manifest has outputMax 1.
