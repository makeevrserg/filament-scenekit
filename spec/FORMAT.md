# SceneKit scene format v1 (Godot exporter -> Filament runtime)

A scene is a folder: `scene.json` plus `images/*.png`. Godot exports it; the Kotlin runtime plays it on Filament.

## Conventions
- Y-up, right-handed, metres; cameras look down -Z (Godot = glTF = Filament, no conversion).
- Quaternions are [x, y, z, w]. Matrices are 16 floats, column-major (Filament / glTF order).
- Nodes are listed parents first; `parent` is an index into `nodes` or -1.
- Time is in seconds.

## scene.json
```
{
  "format": "scenekit", "version": 1,
  "render": {
    "clear": [0, 0, 0, 1],
    "bloom": {"strength": 5.0, "resolution": 128, "levels": 6, "threshold": true, "highlight": 1000.0} | null,
    "tone_mapper": "aces",
    "exposure": {"physical": true, "aperture": 16.0, "shutter": 0.008, "iso": 100.0} | {"physical": false, "ev": 0.0},
    "vignette": {"mid": 0.52, "roundness": 0.5, "feather": 0.86} | null,
    "fxaa": true, "dithering": "temporal",
    "emission_scale": 0.5        // every material strength is multiplied by this (calibration to the reference renderer)
  },
  "camera": {"node": <index>, "yfov": <radians>, "near": 0.1, "far": 1000.0},
  "parameters": [ {"name": "work_elapsed", "type": "number", "default": 0, "min": 0, "max": 1},
                  {"name": "pause", "type": "bool", "default": false},
                  {"name": "start", "type": "trigger"} ],
  "materials": [ {"name": "power_core_1", "blend": "add" | "alpha", "image": "lines3.png" | null,
                  "ramp": [[pos, r, g, b], ...] | [], "tint": [r, g, b], "strength": 300, "opacity": 1,
                  "luminance_alpha": 1, "uv": [scale_x, scale_y, offset_x, offset_y], "linear_picture": false,
                  "ramp_gamma": 0, "alpha_gamma": 1} ],
  "meshes": [ {"name": "ray_5x1", "positions": [x,y,z, ...], "uvs": [u,v, ...], "indices": [i0,i1,i2, ...]} ],
  "nodes": [ {"name": "power_core", "parent": -1, "t": [x,y,z], "r": [x,y,z,w], "s": [x,y,z], "visible": true,
              "mesh": <index> | absent, "material": <index> | absent,
              "cloner": { ... } | absent } ],
  "clips": [ {"name": "spin", "length": 10.0, "loop": true,
              "tracks": [ {"node": <index>, "path": "translation" | "rotation" | "scale",
                           "times": [...], "values": [... 3 or 4 floats per key ...]} ]} ],
  "behaviours": [ {"parameter": "work_elapsed", "type": "scrub", "clip": "growth", "speed": 1, "smoothing": 0.3, "threshold": 1} ],
  "drives": [ {"parameter": "work_elapsed", "material": "power_core_1", "property": "strength", "from": 100, "to": 500, "smoothing": 0} ]
}
```

### Materials
Exactly the existing player material (`sk_emissive_add.mat` / `sk_emissive_alpha.mat`): unlit, emissive =
colour * tint * strength * alpha. `image` is a file in `images/` (sRGB unless `linear_picture`). `ramp` (if not empty)
recolours the picture by its luminance; stops are linear RGB. Same parameter mapping as `instances/scenekit-sample`
`SceneMaterials.kt`.

### Tracks
Linear interpolation between keys; rotation keys are quaternions, interpolated with slerp (nlerp is fine for dense keys).
A clip's time t is in [0, length]; a looping clip wraps.

### Cloner (instances of one mesh under a node)
```
"cloner": {"mesh": <index>, "material": <index>, "count": N,
           "base": [N * 16 floats],                       // each instance's matrix relative to the node
           "tables": [ {"clip": "growth", "mode": "matrix", "loop": false, "samples": K, "data": [K * N * 16]},
                       {"clip": "push", "mode": "translation_add", "loop": true, "samples": K, "data": [K * N * 3]} ]}
```
- Table sample k sits at clip time `k * length / (K - 1)` when `loop` is false, `k * length / K` when true (wraps).
- Values between samples: linear, element by element.
- Instance matrix = base; then each `matrix` table replaces it with its value at its clip's time; then each
  `translation_add` table adds value(t) to the translation (the exporter stores offsets, already relative to the moment the matrix tables were sampled).
- An instance whose matrix has a zero-scale 3x3 is invisible (draw it anyway: zero area).

### Behaviours (what parameters do to clips) - same rules as `ScenePlayer.kt` in scenekit-sample
- `scrub`: number parameter; clip time = (value - min) / (max - min) * length, eased toward it by `smoothing` (seconds, 0 = instant).
- `loop_while` / `loop_while_off`: bool; the clip runs (and wraps) while the value is on / off, holds otherwise.
- `play_once`: trigger; plays the clip once from 0.  `play_while_on`: bool; plays forward while on, holds.
- `rewind`: trigger; resets `play_once` / `play_once_at` clips of the same clip name to 0.
- `play_once_at`: number; plays once when the value rises past `threshold`, re-armed when it drops below.
- A clip no behaviour drives plays from load and loops if `loop`.

### Drives
`property` = "strength" only (v1): material strength = from + (to - from) * normalized parameter, eased by `smoothing`.
