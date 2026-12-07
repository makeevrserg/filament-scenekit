# Brief 2: "editable + identical", with tride-core as a black-box oracle

I did not check the oracle API (no sources resolve); this rests on the coordinator's description. "Exact" means within float32 rounding, not bit-exact. If the API has no binding setter, probes must drive inputs from the manifest (binding defaults, or a transition with a `viewModelChange` action).

## 1. What black-box fitting can reproduce

| Block | Expectation | Probe |
|---|---|---|
| Grid, radial, `select: iterate`; plain effector; sphere and linear fields with remap and contour curve | Exact | Closed form; sweep one parameter at a time. |
| Attract, pushApart (`fromTarget`) | Exact, probably | Fit the falloff from sweeps. Attract `spread` (0.6 in zen `finale_pull`) may be random; probe it first. |
| Timeline sampling, state-machine blends, `exitTime` units, graph cycles | Exact | Key one node property, read `nodeWorlds` over time. |
| `smooth` springs | Exact if fixed-step | Step response with the same total time split into different `tick` sizes. |
| `select: random`, L-system `_rnd`, stochastic rules, `modules` and `pulse` seeds | Exact only if the generator is identified | Dump sequences per seed; match against common Rust generators (rand's SmallRng, Pcg, ChaCha; splitmix). |
| Random effector, Perlin random field | Exact if the hash or table is recovered | Noise probe below. |
| Curl (`stream`, about 20 parameters) | Visual tolerance; exact is doubtful | First test whether position depends only on t or on tick history. |
| L-system sweep/ribbon mesh, `pulse`, bend deformer, `tride_noise` | Outside the oracle | A transform API returns no vertices or pixels (assumption); compare by render. |

**Noise probe.** Use a plain or random effector as a voltmeter: one dense planar cloner (256x256x1), one effector with `position [1,0,0]`, strength 1, `octaves: 1`, `evolution: 0`. Clone displacement along x is then the noise value.

1. Find what the noise is sampled on: change `size` at fixed `count` (position or clone index) and move the cloner node (local or world space).
2. Find the structure: zeros on a lattice mean Perlin-type, a skewed grid means simplex; fit the fade curve on a 1-D slice; solve the gradient at each corner; match the corner-to-gradient map against known tables and hashes (Ken Perlin's permutation, Rust `noise`, `fastnoise-lite`).
3. Vary one input at a time: `evolution`, `octaves`, `loopCells`, and whatever seeds it. The random effector has no seed field, so try `cloner.seed`, the effector id and the node uid.

If the noise uses a permutation table, it can be dumped whole per seed even when the seeding rule stays unknown, and it survives edits to count, size and scale. An unidentified coordinate hash leaves nothing to dump, and tables of sampled outputs survive no edit.

Seeds in the four scenes: 14 distinct cloner seeds, curl 7/10/24, field 123456, L-system 7, modules 31, pulse 0. A block with table status stays Tride-identical only for those seeds; a new seed falls back to our own generator, which has no Tride original to differ from.

Probe results become golden vectors; with random-manifest differential tests against the oracle they form the conformance suite.

## 2. Approaches, revised

Dropped:
- **A (Godot-native first):** AnimationTree cannot hold the 174 transitions' semantics (48 `exitTime`, 44 `pauseWhenExiting`, 13 actions).
- **C (bake):** baked output is not editable.
- **tride-core as the permanent engine:** identity would be free, but it conflicts with the goal of our own runtime.

Both remaining options need an importer from `.trideproject` to a Godot scene that is fully editable and becomes the source (my call: rebuilding 1174 channels by hand is not realistic).

- **B1. Clean-room core, oracle in tests only.** Preview and app both wait for our core; nothing is usable until the noise blocks pass.
- **B3. Strangler (recommended).** The Godot scene maps 1:1 to manifest v8, and the addon also writes manifest v8, because the oracle only evaluates manifests. Evaluation sits behind one interface with two backends: the oracle (reference; Godot preview through a local JVM sidecar) and our core. Blocks move to our core as they pass conformance, each marked exact, tolerance or table. Until a scene's blocks pass, the app plays the addon-written manifest through TrideKit with the existing `.filamat` files (my proposal; holds only while a material's graph structure is unchanged). Risk: I saw only a macOS arm64 runtime artifact for the sidecar.

What separates B1 from B3: where may tride-core run during the transition (CI only, designers' machines, or also the shipped app)? Reimplementing a closed library from its outputs may need a licence check.
