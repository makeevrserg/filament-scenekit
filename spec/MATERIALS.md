# SceneKit v2: Tride material model (reverse-engineered from compiled Filament materials)

Date 2026-12-07. Read-only study of the four .trd exports (busy_6.1, busy_onboarding_1.7, hardwork_9.1, zen_5.1), 20 distinct .filamat files, matinfo 1.81.1. Tride's filamats are Filament material version 81, feature level 1, built with `-p mobile -a opengl -a metal -a vulkan -O --variant-filter stereo,motionVectors`. Material name is `tride_graph_<package>`.

Evidence on disk: unpacked data and all dumps are in /tmp/matstudy (untrusted data, nothing executed from it). Persistent copies: `spec/materials-ref/filamat/<package>.info.txt` (matinfo header), `<package>.fs.0x00.annotated.glsl` / `.vs.0x00.annotated.glsl` (optimised GLSL with the `materialParams.<letter>` members renamed to the real parameter names, written as `P.<name>`), `sk_lib.glsl` (node library) and `templates/*.mat`. Inline quotes labelled "Tride GLSL" are verbatim from those dumps (SPIR-V-optimised, identifiers are `_12345`). Multi-line code blocks in 2.1 and 2.2 are **normalised** from them (identifiers renamed, lines merged, comments added); the full originals are in the annotated dumps.

## 0. Verification status and caveats (read first)

- I compiled scratch .mat files with matc into /tmp/matstudy/tests to check the template (this goes slightly beyond "no building"; nothing was built outside /tmp/matstudy). Results:
  - unlit opaque template: fragment main **identical** to Tride's `def66aa443719542`.
  - unlit add (postLighting): header identical to `6dc5e09e`; the post-user tail of main identical.
  - lit fade streak (gradient_generator + 2 gradient + mix): header identical; user part differs in 3 hunks that are only precision copies (`hp_copy`) and the inlined `NodeCtx` struct. Instanced vertex shader: identical except `M*vec4(p,1)` vs the column-wise expansion Tride's optimiser produced (needs `flipUV: false`, see 3).
  - zen subsurface and noise templates: compile, headers equal, instruction structure equal (96 PCG hashes for 3 noises, same as Tride's meteor). The remaining diff hunks are common-subexpression/inlining differences. They are **not proven bit-equal**; there is no numeric oracle for noise. One known difference: Filament's `texture()` macro in my fragment adds a `frameUniforms.r` LOD-bias argument that Tride's `texture()` calls do not have. The tail of the transmission test is unequal (my test folds roughness/metallic/emissive to constants); not isolated.
- **Not in any sample, not reconstructed:** alphaMode `masked`; mix `blend` values other than `mix` and `multiply`; range `levels` (the uniform exists, shader never reads it); noise types other than `perlin` and `turbulence`; gradient types other than `radial`, `polygonal` and the default seen in zen; repetition mode `mirror` with radial, `clamp` with polygonal; gradient interpolation other than `linear`/`smooth`; image `aspect`/`borderMode` other than `stretch`/`wrap`.
- **Defaults of node inputs absent from the manifest are not recoverable from filamats** (the `compiled.*.table.params` lists name, type and source only; values are set at runtime). Open items, to be probed with the oracle or a Tride editor: gradient_generator default `gradientType` (zen's shader is linear along x; inferred "linear"), `repetition`, `gamma`, `invert`, `polygonSides`; image `power`, `invert`; color_correction `brightness`, `invert`, `gamma`, `contrast`, `gain`, `exposure`, `mask`; noise `seed`, `phase`, `power`, `invert`, `contrast`, `vertexOctaves`; range `input`, `clamp`; mix `mix`, `bg`, `fg`; transform `scale`, `rotation`, `translation`; default gradient (power_core's gradient has no inputs and compiles to 2 stops). `reference/fable/*`, `.trideproject`, `material-graph-layouts.json` and TRIDE-SEMANTICS.md contain no defaults (layouts hold node positions only).
- Materials without a `compiled` entry (busy_6.1 `rest_particle_*`, `particle_red/purple`; most zen materials; hardwork lit particles) have no filamat in the export; their shader is not observed. `268154f730bc337f` (onboarding "Material 15", lit, no graph) is the nearest observed lit/no-graph sample: baseColor = `baseColorFactor*vertex_color` premultiplied, emissive = `emissiveFactor*emissiveStrength`.

## 1. Material params block per filamat

### 1.1 Where it comes from
Each manifest `materialOverrides[i].compiled` has up to three blocks, one per mesh kind: `generated` (vertex attribute `color` required), `instanced` (same graph, Filament instancing plus an instance-transform texture) and `mesh` (no `color`). Cross-referencing datablocks and materials: every procedural datablock (sphere, plane) with a graph material has `generated` (and `instanced` where cloned); imported datablocks use `mesh` (meteor), and additionally `generated` (zen pen_W) or `instanced` (zen organ_E). So `generated` is **inferred** to be "geometry produced by Tride's generators/procedural meshes, which carries a vertex colour"; the exact usage rule is not proven. Each block: `{graphKey, package, materialVersion, table:{params[], requires[], blending, castShadows, groups?, screenRefraction?}}`. `package` is the filamat file name. Packages are shared between materials whose generated shader is identical (streaks_red/pink share `5a373da7`); `graphKey` is a per-variant hash whose input is undetermined (materials with identical structure and different values share one, e.g. particle_pink/particle_red2/blast_particles all use `e890070c...`; the two `streaks_*_center` share one; `streaks_red/pink_around` do not). `table.requires` is attribute shorthand (`color`, `uv0`, `tangents`), `blending` uses Tride names (`transparent` = Filament `fade`).

### 1.2 Parameter list (uniform block `MaterialParams`, std140, in this order)
Each entry is `{name, kind: float|float3|float4, source}`; `source.from` is one of:
- `surface`: a material-level field.
- `node`: `{node, input}`, parameter name `n<k>_<input>`.
- `stop`: gradient stop `{node, rank, color}`, names `n<k>_p<i>` (float position) and `n<k>_c<i>` (float3 colour); stops sorted by position.
- `layer`: `{texture, group}`, name `n<k>_layer` (float, index of the texture inside its array).

`k` is the node's index in compile order: post-order depth-first walk (inputs before the node) starting from the slots in the order baseColor, emissive, bump, opacity (observed baseColor, emissive, bump, and emissive/baseColor before opacity; no sample links both bump and opacity). A node reached twice keeps its first index. Rule: **an input is a uniform iff it is not linked**; a linked input becomes an expression (mix with `fg` linked has only `n_bg`, `n_mix`; zen's `mix` has only `n7_mix`).

Surface parameters and when they exist:

| name | type | present when |
|---|---|---|
| baseColorFactor | float4 | always |
| metallicFactor, roughnessFactor | float | lit and subsurface only |
| emissiveFactor | float3 | emissive slot **not** linked |
| emissiveStrength | float | always |
| rimColor float3, rimPower float | | material has `rim` (all zen filamats) |
| diffuseTransmission float, diffuseTransmissionColor float3 | | material has `diffuseTransmission` (shadingModel subsurface) |
| transmissionFactor, ior | float | material has `transmission`; table gets `screenRefraction:true` |
| bumpHeight | float | bump slot linked |
| _doubleSided | bool | added by Filament when doubleSided is set (unused by the shader) |

Manifest mapping: `baseColor`, `metallic`, `roughness`, `emissive`, `emissiveStrength`, `transmission`, `bumpHeight`, `rim.color/power`, `diffuseTransmission(+Color)` feed the surface uniforms; `ior` has no manifest key (where its uniform value comes from is unobserved). `nodes[id].inputs` feed node uniforms and `.links` select expressions. `materialType` unlit/lit -> shadingModel, diffuseTransmission present -> subsurface. `doubleSided`, `alphaMode` -> section 3.

Node uniforms by node type (order as compiled):
- tride_transform: scale float3, rotation float3 (degrees), translation float3.
- tride_image: layer, power, invert (texture lives in sampler array `tride_images_<g>`; `groups[]` = `{sampler, srgb, width, height, textures[]}`; one array per (colour space, size): meteor has `tride_images_0` srgb 1024 and `tride_images_1` linear 1024 for the bump map).
- tride_gradient_generator: repetition, polygonSides, gamma, invert.
- tride_gradient: stops only.
- mix: bg (float3), fg (float3), mix (float), each only if unlinked. `blend` is compile-time.
- tride_color_correction: brightness, invert, hue, saturation, gamma, contrast, gain, exposure, mask.
- tride_noise: power, octaves, omega, lacunarity, invert, gamma, contrast, seed, phase, loopCells, vertexOctaves (last only for nodes that have it), all highp. `noiseType` is compile-time.
- tride_range: input (float3, if unlinked), inputMin, inputMax, outputMin, outputMax, levels, clamp. `interpolation` compile-time.
- tride_color: color (float3).

### 1.3 Filamat summary (details per file in materials-ref/filamat/*.info.txt)
Columns: Inst = Filament `instanced`, DS = doubleSided, TS = depth variant dithers alpha (transparent shadow), "b6/bo/hw/zn" = scene prefixes.

| package | model | blending | Inst | DS | requires | TS | refraction | used by |
|---|---|---|---|---|---|---|---|---|
| 02db0f4ef8f1ce15 | lit | fade | Y | - | tangents+color+uv0 | Y | - | b6:streaks_red_around[instanced], b6:streaks_pink_around[instanced] |
| 1f17ef22570c24da | lit | fade | - | Y | tangents+color | Y | - | b6:sphere[generated] |
| 23a44d9c1a2709bf | lit | add | Y | Y | tangents+color+uv0 | - | - | b6:power_core_2[instanced] |
| 2abc868a2fd255aa | lit | fade | Y | - | tangents+color+uv0 | Y | - | b6:streaks_pink_center[instanced], b6:streaks_red_center[instanced] |
| 539e2563fcee8859 | unlit | add | Y | Y | color+uv0 | - | - | b6:power_core_1[instanced] |
| 541e5890b5762fec | lit | add | - | Y | tangents+color+uv0 | - | - | b6:power_core_2[generated] |
| 5a373da73130609e | lit | fade | - | - | tangents+color+uv0 | Y | - | b6:streaks_red_around[generated], b6:streaks_pink_around[generated] |
| 6dc5e09e2dcd31f0 | unlit | add | - | Y | color+uv0 | - | - | b6:power_core_1[generated] |
| 8253f4f8118c13e1 | lit | fade | - | - | tangents+color+uv0 | Y | - | b6:streaks_pink_center[generated], b6:streaks_red_center[generated] |
| def66aa443719542 | unlit | opaque | - | - | color | - | - | b6:particle_pink[generated], b6:particle_red2[generated] |
| e7d4d70ba38d3c9d | unlit | opaque | Y | - | color | - | - | b6:particle_pink[instanced], bo:particle_pink[instanced] |
| 268154f730bc337f | lit | fade | - | - | tangents+color | Y | screenspace/thin | bo:Material 15[generated] |
| 4110237ea0530a37 | unlit | fade | Y | - | color | Y | - | hw:fire_particles_1[instanced], hw:fire_particles_2[instanced] |
| 563acc9d30c5fd08 | unlit | fade | - | - | color | Y | - | hw:fire_particles_1[generated], hw:fire_particles_2[generated] |
| 9c0185381638c5da | unlit | opaque | - | Y | tangents+color+uv0 | - | - | hw:smoke_mat[generated] |
| a7a3eb26283f0284 | lit | opaque | - | - | tangents+uv0 | - | - | hw:meteor_mat[mesh] |
| 14fd534b08b37d8c | subsurface | opaque | - | Y | tangents+color+uv0 | - | - | zn:pen_W_mat[generated] |
| 8c2df77212e7dd46 | subsurface | opaque | Y | Y | tangents+color | - | - | zn:organ_E_mat[instanced] |
| b4a644be9cb8318c | subsurface | opaque | - | Y | tangents+uv0 | - | - | zn:pen_W_mat[mesh] |
| e7364d3d51750313 | subsurface | opaque | - | Y | tangents | - | - | zn:organ_E_mat[mesh] |

`generated` and `mesh` variants differ from `instanced` only in the vertex stage (and in `requires color`). Uniform names and fragment code are identical (verified: fragment diff of `def66aa4` vs `e7d4d70b` is empty).

## 2. Shader code

### 2.1 Vertex stage (Filament-generated plus Tride additions)
Attribute locations (all variants): `mesh_position` 0 (vec4), `mesh_tangents` 1 (quaternion; lit, subsurface and bump), `mesh_color` 2, `mesh_uv0` 3 (vec2). **Tride's materials use `flipUV: false`** (the VS passes `mesh_uv0` unchanged; Filament's default would write `vec2(u, 1-v)`). `vertex_color = mesh_color`, `vertex_uv01 = mesh_uv0`.

Instanced variants (Tride GLSL, `2abc868a`; position-only variant is identical without the normal line):
```glsl
int _8896=((objectUniforms.a[0].flagsChannels & 8192)!=0) ? instance_index : 0;   // Filament InstanceBuffer
mat4 _15417=mat4(vec4(texelFetch(materialParams_instanceTransforms,ivec2(0,instance_index),0)),
                 vec4(texelFetch(materialParams_instanceTransforms,ivec2(1,instance_index),0)),
                 vec4(texelFetch(materialParams_instanceTransforms,ivec2(2,instance_index),0)),
                 vec4(texelFetch(materialParams_instanceTransforms,ivec2(3,instance_index),0)));
worldNormal = normalize(N * (mat3(_15417[0].xyz,_15417[1].xyz,_15417[2].xyz) * (inverse(N) * _6805.worldNormal)));  // N = worldFromModelNormalMatrix
worldPosition = worldFromModelMatrix * vec4((_15417 * vec4(mesh_position.xyz,1.0)).xyz, 1.0);
```
`instanceTransforms` is a `sampler2D float` parameter (RGBA32F: 4 texels x N instances, row = instance index, column-major mat4; binding 1, visible to vertex and fragment). The instance matrix is applied in model space before the renderable's matrix; normals use the matrix's 3x3 (no inverse-transpose).

Any material with a noise node declares two custom varyings `trideObject`, `trideNormal` (vec4 each): `trideObject = (mesh_position.xyz, acc_B)`, `trideNormal = (objectSpaceNormal, acc_A)`, `objectSpaceNormal = normalize(inverse(worldFromModelNormalMatrix) * worldNormal)`. Noise reads `trideObject.xyz` as its position (`NodeCtx.pos`); the `.w` channels carry the vertex-stage octaves (2.3).

### 2.2 Fragment: slot assembly (verbatim patterns)
All node values are vec4 RGBA; wherever a scalar is needed (gradient input, opacity, mix amount, range->opacity, polygon/radial value into a gradient) the shader uses `clamp(dot(rgb, vec3(0.2126,0.7152,0.0722)), 0.0, 1.0)`. Unlinked gradient input = 0.0.

Opaque unlit (`def66aa4`, no graph), entire body:
```glsl
MaterialInputs(materialParams.a*vertex_color, vec4(materialParams.b*materialParams.c, 0.0), ...)   // baseColorFactor*vertex_color ; emissiveFactor*emissiveStrength, w = 0
fragColor = vec4(base.xyz + emissive.xyz*mix(1.0, frameUniforms.x, emissive.w), base.w)           // Filament unlit, emissive.w=0 so exposure is NOT applied
```

baseColor slot linked to graph value g (streaks, `5a373da7`), opacity slot linked to o, emissive linked to the same g:
```glsl
vec3 _12578 = max(g.xyz, vec3(0.0));
vec4 _12468 = vec4(_12578, P.baseColorFactor.w*g.w) * vertex_color;                 // factor.rgb is ignored when linked
_12468.w   *= clamp(dot(o.xyz, vec3(0.2126,0.7152,0.0722)), 0.0, 1.0);             // opacity slot
baseColor   = vec4(_12468.xyz*_12468.w, _12468.w);                                  // fade: premultiplied by Tride code
emissive    = vec4(_12578*P.emissiveStrength, 0.0);                                 // graph rgb, NOT multiplied by vertex_color
roughness = P.roughnessFactor; metallic = P.metallicFactor;
```
Slot rules: baseColor unlinked -> `baseColorFactor*vertex_color`; emissive unlinked -> `emissiveFactor*emissiveStrength`; emissive linked -> `max(g.rgb,0)*emissiveStrength` (w=0 always); opacity unlinked -> alpha untouched; roughness and metallic never linked in samples.

**alphaMode:**

| manifest | Filament blending | Tride fragment code | other |
|---|---|---|---|
| opaque (or absent) | opaque | baseColor straight (not premultiplied) | |
| blend | fade | `baseColor.rgb *= baseColor.a` (user premultiply, Filament un-premultiplies for lighting: `baseColor.xyz/max(baseColor.w,6.1035156e-05)`) | `transparentShadow: true`: depth variant is `if (fract(52.982918*fract(dot(gl_FragCoord.xy,vec2(0.06711056,0.00583715)))) >= baseColor.w) discard;` (Filament-generated) |
| add | add | baseColor **not** premultiplied; `material.postLightingColor = vec4(baseColor.w)`, `postLightingBlending: multiply` | final: `fragColor = mix(c, c*postLightingColor, 1.0)` after lighting and emissive; Filament forces fog colour to black for add; `castShadows` false (depth variant is an empty main) |
| masked | not observed | | |

Unlit fade tail (Filament): `base.xyz + emissive.xyz*(mix(1,exposure,w)*base.w)`, i.e. emissive is faded with alpha. Lit fade ends with `vec4(lit*base.w, base.w)` plus emissive times alpha (standard).

**Lit defaults** seen in the initial `MaterialInputs`: roughness 1, metallic 0, reflectance 0.5, ao 1, emissive (0,0,0,1), then Tride overrides. `specularAntiAliasing` off (variance 0.15 / threshold 0.2 are the unused Filament defaults), `shadowMultiplier: false` on unlit only.

**rim** (zen, in emissive; `NoV = max(dot(shading_normal, shading_view), 0.0001)`):
```glsl
emissive = vec4(max(g.xyz,0.0)*P.emissiveStrength + P.rimColor*pow(max(1.0-shading_NoV, 0.0), max(P.rimPower, 0.001)), 0.0);
```

**diffuseTransmission** (zen, shadingModel subsurface; no custom lighting code):
```glsl
float k = 1.0 - clamp(P.diffuseTransmission, 0.0, 1.0);
baseColor = vec4(base.xyz*k, base.w);   // thickness = k; subsurfacePower = 12.234 (constant); subsurfaceColor = P.diffuseTransmissionColor
```

**transmission** (`268154f7`; `refractionMode: screenspace`, `refractionType: thin`; Filament native, uses `sampler0_ssr`):
```glsl
baseColor premultiplied as for fade; transmission = P.transmissionFactor; ior = P.ior;   // thickness left at the Filament default 0.5
```

**bump** (meteor, `a7a3eb26`; tangent frame from `mesh_tangents`; derivative bump mapping, in `sk_bump` below). `h = dot(image.rgb, luma) * bumpHeight` (not clamped), result written to `material.normal` before `prepareMaterial`.

### 2.3 Node code
Reconstructed from the optimised GLSL; the compile-checked library is `materials-ref/sk_lib.glsl` (reproduced here). Quoted Tride lines that fix each formula are in comments.
```glsl
const vec3 SK_LUMA = vec3(0.2126, 0.7152, 0.0722);
    float sk_luma(vec3 c) { return clamp(dot(c, SK_LUMA), 0.0, 1.0); }

    // transform node, 3D (noise): rotation XYZ in degrees, order Rx*Ry*Rz, scale 0 behaves as +1e-6 magnitude
    vec3 sk_xf3(vec3 p, vec3 scale, vec3 rotDeg, vec3 translation) {
        vec3 r = radians(rotDeg);
        float cx = cos(r.x), sx = sin(r.x), cy = cos(r.y), sy = sin(r.y), cz = cos(r.z), sz = sin(r.z);
        mat3 Rx = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, cx, -sx), vec3(0.0, sx, cx));
        mat3 Ry = mat3(vec3(cy, 0.0, sy), vec3(0.0, 1.0, 0.0), vec3(-sy, 0.0, cy));
        mat3 Rz = mat3(vec3(cz, -sz, 0.0), vec3(sz, cz, 0.0), vec3(0.0, 0.0, 1.0));
        return ((Rx * Ry) * Rz * (p - translation)) / (max(abs(scale), vec3(1e-6)) * (step(vec3(0.0), scale) * 2.0 - vec3(1.0)));
    }
    // transform node, 2D (uv): input is (u, 1-v); pivot is the centre
    vec2 sk_xf2(vec2 uv, vec3 scale, vec3 rotDeg, vec3 translation) {
        float a = radians(rotDeg.z);
        float c = cos(a), s = sin(a);
        vec2 sc = scale.xy;
        return (mat2(vec2(c, -s), vec2(s, c)) * ((uv - vec2(0.5)) - translation.xy)) / (max(abs(sc), vec2(1e-6)) * (step(vec2(0.0), sc) * 2.0 - vec2(1.0))) + vec2(0.5);
    }
    // gradient_generator
    float sk_rep(float x, float repetition, bool mirror) {
        x *= repetition;
        return mirror ? 1.0 - abs(mod(x, 2.0) - 1.0) : clamp(x, 0.0, 1.0);
    }
    float sk_gen_post(float g, float gamma, float invert) {
        float r = (gamma == 1.0) ? g : pow(max(g, 0.0), max(gamma, 0.01));
        return mix(r, 1.0 - r, clamp(invert, 0.0, 1.0));
    }
    float sk_gen_radial(vec2 uv) { return length(uv - vec2(0.5)) * 2.0; }
    float sk_gen_polygon(vec2 uv, float sides) {
        vec2 c = uv - vec2(0.5);
        float n = max(floor(sides + 0.5), 3.0);
        float sector = 6.2831855 / n;
        float a = atan(c.y, c.x);
        return length(c) * 2.0 * cos(a - sector * floor(a / sector + 0.5));
    }
    // gradient: t = sk_luma(input.rgb); stops chained, segment k uses (p[k-1], p[k])
    vec3 sk_seg(float t, float p0, vec3 c0, float p1, vec3 c1, bool smoothInterp) {
        float f = clamp((t - p0) / max(p1 - p0, 1e-6), 0.0, 1.0);
        return mix(c0, c1, smoothInterp ? smoothstep(0.0, 1.0, f) : f);
    }
    // range
    vec3 sk_range(vec3 x, float inMin, float inMax, float outMin, float outMax, float clampFlag, bool smoothInterp) {
        float d = inMax - inMin;
        vec3 t = (x - vec3(inMin)) / vec3((abs(d) < 1e-6) ? 1e-6 : d);
        t = smoothInterp ? smoothstep(vec3(0.0), vec3(1.0), t) : mix(t, clamp(t, vec3(0.0), vec3(1.0)), vec3(step(0.5, clampFlag)));
        return mix(vec3(outMin), vec3(outMax), t);
    }
    // color_correction
    vec4 sk_cc(vec4 inp, float brightness, float invert, float hue, float saturation, float gamma, float contrast, float gain, float exposure, float mask) {
        vec3 x = inp.rgb * brightness;
        x = mix(x, vec3(1.0) - x, vec3(clamp(invert, 0.0, 1.0)));
        vec4 k1 = mix(vec4(x.zy, -1.0, 2.0 / 3.0), vec4(x.yz, 0.0, -1.0 / 3.0), step(x.z, x.y));
        vec4 k2 = mix(vec4(k1.xyw, x.x), vec4(x.x, k1.yzx), step(k1.x, x.x));
        float d = k2.x - min(k2.w, k2.y);
        vec3 hsv = vec3(abs(k2.z + (k2.w - k2.y) / (6.0 * d + 1e-10)), d / (k2.x + 1e-10), k2.x);
        hsv.x = fract(hsv.x + 0.5 * hue);
        hsv.y *= max(saturation, 0.0);
        vec3 rgb = mix(vec3(1.0), clamp(abs(mod(vec3(hsv.x * 6.0) + vec3(0.0, 4.0, 2.0), vec3(6.0)) - vec3(3.0)) - vec3(1.0), vec3(0.0), vec3(1.0)), vec3(hsv.y)) * hsv.z;
        vec3 o = (pow(max(rgb, vec3(0.0)), vec3(1.0 / max(gamma, 0.01))) - vec3(0.5)) * (1.0 + contrast) + vec3(0.5);
        o *= gain * exp2(exposure);
        return vec4(mix(inp.rgb, o, vec3(clamp(mask, 0.0, 1.0))), inp.a);
    }
    // mix node: bg/fg vec4 (fg of a tride_color is vec4(color, 1)), amount already scalar
    vec4 sk_mix(vec4 bg, vec4 fg, float amount, bool multiply) {
        return mix(bg, multiply ? bg * fg : fg, vec4(clamp(amount, 0.0, 1.0)));
    }
    // image node post-processing (rgb only, alpha untouched)
    vec3 sk_img(vec3 c, float invert, float power) { return mix(c, vec3(1.0) - c, vec3(clamp(invert, 0.0, 1.0))) * power; }
    // bump (Mikkelsen derivative bump), returns tangent-space normal; h = luma(image) * bumpHeight (unclamped)
    vec3 sk_bump(float h, vec3 P, vec3 N, mat3 tbn) {
        vec3 dpdx = dFdx(P), dpdy = dFdy(P);
        vec3 r1 = cross(dpdy, N);
        float det = dot(dpdx, r1);
        float dhx = dFdx(h), dhy = dFdy(h);
        vec3 nw = (det != 0.0) ? normalize(N * abs(det) - ((r1 * dhx + cross(N, dpdx) * dhy) * sign(det))) : N;
        return normalize(inverse(tbn) * nw);
    }
```

**image sampling.** No transform linked: `texture(arr, vec3(uv0, layer))` (uv0 as is). With a transform linked: `t = sk_xf2(vec2(u, 1.0-v), ...)` then `texture(arr, vec3(vec2(t.x, 1.0-t.y), layer))`. Result `vec4(sk_img(rgb, invert, power), tex.a)`. Tride GLSL: `texture(materialParams_tride_images_0,vec3(vec2(_24220.x,1.0-_24220.y),P.n1_layer)).xyz`. `colorSpace: srgb` selects an sRGB-format array (hardware decode); wrap/filter are CPU-side sampler state (not in the filamat).

**gradient_generator.** value = `sk_gen_post(sk_rep(x, repetition, mirror), gamma, invert)`, with x = `sk_gen_radial(uv)` (radial), `sk_gen_polygon(uv, sides)` (polygonal), or the transformed uv's `.x` (zen default, no gradientType in the manifest). uv = uv0, or the 2D transform output flipped back, `vec2(t.x, 1.0-t.y)` (radial/polygon; Tride GLSL `_6552=vec2(_24245.x,1.0-_24245.y)`). `mirror` form is observed for polygonal, `clamp` for radial and linear; the output feeds a gradient (or any scalar consumer) as `vec4(vec3(value),1.0)`.

**gradient.** `t = sk_luma(input.rgb)`; color = ramp over stops, segment k mixes the previous result with stop k: `mix(prev, c_k, clamp((t - p_(k-1))/max(p_k - p_(k-1), 1e-6), 0, 1))` (3 stops: Tride GLSL `mix(mix(c0,c1,clamp((t-p0)/max(p1-p0,1e-06),0.0,1.0)),c2,clamp((t-p1)/max(p2-p1,1e-06),0.0,1.0))`). `interpolation: smooth` wraps the clamped factor in `smoothstep(0,1,.)` (seen on 2 stops). Output `vec4(color, 1.0)`. `sk_seg` is one segment.

**mix.** `sk_mix(bg, fg, amount, multiply)`; `amount` = the `mix` uniform or, if linked, `sk_luma(link.rgb)`; unlinked bg/fg are `vec4(uniform_rgb, 1.0)`. Tride GLSL (zen multiply): `mix(_8673, _8673*vec4(P.n1_color,1.0), vec4(clamp(P.n2_mix,0.0,1.0)))`; (blend mix) `mix(vec4(P.n3_bg,1.0), fg, vec4(clamp(P.n3_mix,0.0,1.0)))`. Alpha of bg is preserved in multiply.

**tride_color.** uniform float3, used as `vec4(color, 1.0)`.

**range.** `sk_range`; smoothstep variant has no separate clamp. Tride GLSL (smoke): `mix(vec3(P.n11_outputMin),vec3(P.n11_outputMax),smoothstep(vec3(0.0),vec3(1.0),(x-inMin)/vec3((abs(d)<1e-06)?1e-06:d)))`. `levels` is never read.

**color_correction.** Order: brightness multiply, invert, RGB->HSV, hue shift by `0.5*hue` turns (hue 2 = full turn), saturation multiply, HSV->RGB, gamma (`pow(rgb,1/max(gamma,0.01))`), contrast around 0.5, gain*2^exposure, then mix with the **un-corrected input** by clamp(mask). Alpha passes through.

**noise (tride_noise v2).** 3D Perlin plus a looping time dimension: 4D "improved noise" gradient (Ken Perlin's 32 gradients: `g=h>>27`; u = g<24?x:y, v = g<16?y:z, w = g<8?z:t; signs from bits 0,1,2), quintic fade `6t^5-15t^4+10t^3`, lattice hash = PCG (`747796405u, 2891336453u, 277803737u, >>22`). Position is `NodeCtx.pos` = object-space `trideObject.xyz` (never world space), run through the 3D transform. Tride GLSL, hash and gradient pick of one corner:
```glsl
highp uint _8556=(_22563*747796405u)+2891336453u;     // seed -> pcg state
highp uint _17202=((_8556 >> ((_8556 >> 28u)+4u)) ^ _8556)*277803737u;
...
highp uint _7645=((_17218 >> 22u) ^ _17218) >> 27u;   // gradient index
highp float _21381=(_7645<24u) ? _15510 : _12963;     // u
highp float _17361=(_7645<16u) ? _12963 : _12964;     // v
highp float _13401=(_7645<8u) ? _12964 : _17791;      // w (t = fractional time)
```
Per octave i: `hOct = pcg(pcg(seed) + i)`; lattice hash `H(x,y,z) = pcg(pcg(pcg(hOct+x)+y)+z)`; gradient hash `pcg(H + timeCell)` where `timeCell = floor(phase_frac * (loopCells<<i)) mod (loopCells<<i)`, the other layer uses `(timeCell+1) mod cells` with t-1, and the two layers are blended with fade(t). `acc += amp*n` (perlin) or `amp*(|n| - 0.2372)` (turbulence); `ss += amp^2`; `amp *= omega`, `freq *= lacunarity`. Parameter handling: `seed = uint(int(floor(seed)))`, `octaves = clamp(floor(o+0.5),1,16)`, `omega = clamp(.,0,1)`, `lacunarity = clamp(.,1,8)`, `loopCells = clamp(floor(c+0.5),1,65536)`, `phase = fract(phase)`.
Node output (Tride GLSL `pow(clamp((0.5*_11241)+0.5,0.0,1.0),max(P.n3_gamma,0.01))`, turbulence `(1.0*(acc/sqrt(ss)))+0.4`):
```glsl
uint sk_pcg(uint v) {
        uint s = v * 747796405u + 2891336453u;
        uint w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
        return (w >> 22u) ^ w;
    }
    float sk_g4(uint h, float x, float y, float z, float t) {
        uint g = h >> 27u;
        float u = (g < 24u) ? x : y;
        float v = (g < 16u) ? y : z;
        float w = (g < 8u) ? z : t;
        return (((g & 1u) == 0u) ? u : -u) + (((g & 2u) == 0u) ? v : -v) + (((g & 4u) == 0u) ? w : -w);
    }
    float sk_cube(uvec4 hz0, uvec4 hz1, uint cell, vec3 f, float ft, vec3 u) {
        float n000 = sk_g4(sk_pcg(hz0.x + cell), f.x,       f.y,       f.z,       ft);
        float n100 = sk_g4(sk_pcg(hz0.y + cell), f.x - 1.0, f.y,       f.z,       ft);
        float n010 = sk_g4(sk_pcg(hz0.z + cell), f.x,       f.y - 1.0, f.z,       ft);
        float n110 = sk_g4(sk_pcg(hz0.w + cell), f.x - 1.0, f.y - 1.0, f.z,       ft);
        float n001 = sk_g4(sk_pcg(hz1.x + cell), f.x,       f.y,       f.z - 1.0, ft);
        float n101 = sk_g4(sk_pcg(hz1.y + cell), f.x - 1.0, f.y,       f.z - 1.0, ft);
        float n011 = sk_g4(sk_pcg(hz1.z + cell), f.x,       f.y - 1.0, f.z - 1.0, ft);
        float n111 = sk_g4(sk_pcg(hz1.w + cell), f.x - 1.0, f.y - 1.0, f.z - 1.0, ft);
        float z0 = mix(mix(n000, n100, u.x), mix(n010, n110, u.x), u.y);
        float z1 = mix(mix(n001, n101, u.x), mix(n011, n111, u.x), u.y);
        return mix(z0, z1, u.z);
    }
    float sk_fade(float t) { return t * t * t * (t * (t * 6.0 - 15.0) + 10.0); }
    float sk_noise4(vec3 p, float t, uint hOct, uint cells) {
        vec3 fl = floor(p);
        vec3 f = p - fl;
        uvec3 ic = uvec3(ivec3(fl));
        float tf = floor(t);
        float ft = t - tf;
        uint w0 = uint(tf) % cells;
        uint w1 = (w0 + 1u) % cells;
        uint hx0 = sk_pcg(hOct + ic.x);
        uint hx1 = sk_pcg(hOct + ic.x + 1u);
        uint hxy00 = sk_pcg(hx0 + ic.y);
        uint hxy10 = sk_pcg(hx1 + ic.y);
        uint hxy01 = sk_pcg(hx0 + ic.y + 1u);
        uint hxy11 = sk_pcg(hx1 + ic.y + 1u);
        uvec4 hz0 = uvec4(sk_pcg(hxy00 + ic.z), sk_pcg(hxy10 + ic.z), sk_pcg(hxy01 + ic.z), sk_pcg(hxy11 + ic.z));
        uvec4 hz1 = uvec4(sk_pcg(hxy00 + ic.z + 1u), sk_pcg(hxy10 + ic.z + 1u), sk_pcg(hxy01 + ic.z + 1u), sk_pcg(hxy11 + ic.z + 1u));
        vec3 u = vec3(sk_fade(f.x), sk_fade(f.y), sk_fade(f.z));
        float a = sk_cube(hz0, hz1, w0, f, ft, u);
        float b = sk_cube(hz0, hz1, w1, f, ft - 1.0, u);
        return mix(a, b, sk_fade(ft));
    }
    float sk_fbm(vec3 p, float seed, float phase, float loopCells, float octaves, float omega, float lacunarity, bool turbulence) {
        uint h0 = sk_pcg(uint(int(floor(seed))));
        uint cells0 = uint(clamp(floor(loopCells + 0.5), 1.0, 65536.0));
        int n = int(clamp(floor(octaves + 0.5), 1.0, 16.0));
        float om = clamp(omega, 0.0, 1.0);
        float lac = clamp(lacunarity, 1.0, 8.0);
        float ph = fract(phase);
        float acc = 0.0, ss = 0.0, amp = 1.0, freq = 1.0;
        for (int i = 0; i < 16; i++) {
            if (i >= n) break;
            uint cells = cells0 << uint(i);
            uint hOct = sk_pcg(h0 + uint(i));
            float v = sk_noise4(p * freq, ph * float(cells), hOct, cells);
            acc += amp * (turbulence ? (abs(v) - 0.2372) : v);
            ss += amp * amp;
            amp *= om;
            freq *= lac;
        }
        return acc / sqrt(ss);
    }
float sk_noise_node(vec3 p, float seed, float phase, float loopCells, float octaves, float omega, float lacunarity, float gamma, float contrast, float invert, float power, bool turbulence) {
        float v = sk_fbm(p, seed, phase, loopCells, octaves, omega, lacunarity, turbulence);
        v = turbulence ? (1.0 * v + 0.4) : (0.5 * v + 0.5);
        v = (pow(clamp(v, 0.0, 1.0), max(gamma, 0.01)) - 0.5) * (1.0 + contrast) + 0.5;
        return mix(v, 1.0 - v, clamp(invert, 0.0, 1.0)) * power;
    }
```
Node result is `vec4(vec3(sk_noise_node(...)), 1.0)`. With no transform linked (sphere `noise_3`, smoke `noise_6`, both observed) the position is the raw `trideObject.xyz` / `mesh_position`. **`sk_fbm` as printed evaluates every octave per fragment** (no vertex split); the busy_6.1 sphere will therefore differ visibly until the split below is added.

**vertexOctaves (changes the look, must be reproduced).** With `nv = min(clamp(floor(vertexOctaves+0.5),0,16), octaves)`, octaves `i < nv` are summed in the **vertex shader** (same formula, position = transform(mesh_position)), written to a varying `.w`, interpolated across the triangle; the fragment shader starts `acc` from that varying and only evaluates octaves `i >= nv` (amp and freq still advance for `i < nv`). Result `acc/sqrt(ss_total)`. In the busy_6.1 sphere, `noise` and `noise_3` have `octaves 3.7 (=4)` and `vertexOctaves 4`, so they are computed **only per vertex** and look Gouraud-interpolated. Mapping observed: the first such node (n3) uses `trideNormal.w`, the second (n6) uses `trideObject.w`; behaviour with more than two is not observed. Matching pairs in the sphere (Tride GLSL): vertex `_11226.w=_13136;` (n3 acc into `trideNormal.w`) with fragment `_13137=variable_trideNormal.w;` (n3 loop start); vertex `_20451.w=_13137;` (n6 acc into `trideObject.w`) with fragment `_13140=variable_trideObject.w;` (n6 loop start). Vertex acc update: `acc + amp*noise` (perlin).

## 3. Material-level settings per filamat
From matinfo and the raw chunks (MAT_BLEN/REFM/REFT/PROP/REQA...). Same in all 20 files: `cull back`, `transparency default`, object vertex domain, DWRI=1 with DEWS=0 (depthWrite **not set explicitly**; a template without `depthWrite` compiles to identical chunks, so leave it unset), depth test and colour write on, stereo and motion-vector variants filtered, shadow multiply false (unlit only), specular AA off, clear coat IOR change true, no constants.

| setting | values observed -> .mat |
|---|---|
| shadingModel | `unlit`; `lit` (graph or plain lit); `subsurface` (zen, because of diffuseTransmission) |
| blending | opaque / fade (alphaMode blend) / add |
| transparentShadow | true for every fade filamat (depth variant has the dither discard); false for opaque and add. Confirmed: my scratch template with `transparentShadow: true` produces the same dither-discard depth variant |
| culling / doubleSided | `culling: back`; `doubleSided: true` only when the material says so (stored as explicit, DOSS=1) |
| refraction | `refractionMode: screenspace`, `refractionType: thin` for the one transmission material |
| postLightingBlending | `multiply` for add |
| flipUV | `false` |
| instanced | `true` for the cloner (`instanced`) variants, with the `materialVertex` block of 2.1; this also turns on `Has custom depth`, so that matinfo flag alone does not mean transparentShadow |
| requires | position always; `tangents` for lit/subsurface and for the unlit smoke material (the only unlit noise sample, so that rule is observed once); `color` for generated and instanced; `uv0` when a node reads uv0 (image, gradient_generator) |
| properties (MAT_PROP bitmask) | lit: baseColor, roughness, metallic; unlit: baseColor; plus emissive; subsurface adds thickness, subsurfacePower, subsurfaceColor; add adds postLightingColor; transmission adds transmission, ior; bump adds normal |
| castShadows (table) | true except add (false); runtime renderable flag |
| depthWrite | not set (template leaves it unset; effective state for fade/add is Filament's default) |

## 4. Per-instance colour from cloners
The shaders carry **no per-instance colour channel**: fragment colour is always `baseColorFactor * vertex_color`, and `vertex_color = mesh_color` (attribute location 2, `requires color`) in every variant, including the instanced ones. All seven instanced vertex shaders read exactly one extra texture (`instanceTransforms`, columns 0-3, position and normal only) and no second per-instance fetch. So:
- mesh variant (imported): no vertex colour at all (`requires` has no `color`; baseColor has no vertex_color factor).
- generated variant: colour comes from the mesh's `color` vertex attribute; if cloner output is merged into such a mesh (inferred, see 1.1) this is where per-clone colour would live.
- instanced variant: colour is the shared mesh's `color` attribute; a per-clone colour from effectors could only reach the shader through vertex data, not through any path visible here.
TRIDE-SEMANTICS.md reports (manifest scan) that every effector has `color.mode = "off"` in all four scenes (I saw one effector, `random_9`, myself), and that the oracle's `generatorModuleColors` (RGBA16F) is white; so the per-clone colour is white in every scene and the runtime path is **unobserved**. Colour is applied to baseColor only (alpha too), never to emissive. For our generator: keep `baseColorFactor * getColor()`, and if per-clone colour is ever needed, add a fifth texel column to our own instance texture.

## 5. Proposed template for our generated .mat
Generator input: a material record (type, alphaMode, doubleSided, surface values, rim, diffuseTransmission, transmission, bumpHeight, node graph), mesh kind (mesh/generated/instanced). Steps:
1. Walk the graph post-order from slots baseColor, emissive, bump, opacity; number nodes; collect uniforms in the order of 1.2 (one uniform per unlinked input; stops as `n<k>_p<i>/c<i>`; `n<k>_layer` for images; group images by (srgb, size) into `sampler2dArray tride_images_<g>`).
2. Emit the header below; `requires`: uv0 if an image or gradient_generator is used, `color` unless the mesh kind is mesh, tangents are implicit for lit/subsurface (unlit with noise: add `tangents`).
3. Emit `sk_lib.glsl` (once), then one statement per node in order, then the slot assembly of 2.2, then the shading-model assignments.

Header (Filament 1.81 syntax, checked with matc):
```
material {
    name : tride_graph_<hash>,
    shadingModel : unlit | lit | subsurface,
    blending : opaque | fade | add,
    transparentShadow : true,            // fade only
    postLightingBlending : multiply,     // add only
    culling : back,
    doubleSided : true,                  // only when the manifest says so
    shadowMultiplier : false,            // unlit only
    flipUV : false,
    instanced : true,                    // instanced mesh kind only (+ vertex block)
    refractionMode : screenspace, refractionType : thin,   // transmission only
    requires : [ color, uv0 ],
    variables : [ trideObject, trideNormal ],              // any material with a noise node (smoke, meteor, sphere all declare them)
    parameters : [ ... ]
}
```
Compile options to match Tride: `matc -p mobile -a opengl -a metal -a vulkan --variant-filter stereo,motionVectors -O` (desktop Filament: add `-p all` as in PLAN).

### Example A: busy_6.1 `streaks_red_around` (lit, blend, instanced); compile-checked, fragment equals Tride's up to precision copies
Full file: `materials-ref/templates/streaks_lit_fade_instanced.mat` (and the non-instanced `streaks_lit_fade.mat`). Node mapping: n0 gradient_generator (radial, repetition 1.09, gamma 0.01, invert 1, clamp), n1 gradient (black -> red @0.818, drives baseColor and emissive), n2 gradient_2 (black -> white @0.035), n3 mix (bg: manifest-default, unobserved; mix 1; fg = n2; drives opacity). Fragment core:
```glsl
float g = clamp(length(getUV0() - vec2(0.5)) * 2.0 * materialParams.n0_repetition, 0.0, 1.0);
float t = sk_luma(vec3(sk_gen_post(g, materialParams.n0_gamma, materialParams.n0_invert)));
vec4 n1 = vec4(sk_ramp2(t, n1_p0, n1_c0, n1_p1, n1_c1), 1.0);
vec4 n2 = vec4(sk_ramp2(t, n2_p0, n2_c0, n2_p1, n2_c1), 1.0);
vec4 n3 = mix(vec4(materialParams.n3_bg, 1.0), n2, vec4(clamp(materialParams.n3_mix, 0.0, 1.0)));
vec3 rgb = max(n1.rgb, vec3(0.0));
vec4 c = vec4(rgb, materialParams.baseColorFactor.a * n1.a) * getColor();
c.a *= sk_luma(n3.rgb);
c.rgb *= c.a;
material.baseColor = c;
material.roughness = materialParams.roughnessFactor;
material.metallic = materialParams.metallicFactor;
material.emissive = vec4(rgb * materialParams.emissiveStrength, 0.0);
```
(The template file inlines `sk_ramp2`, the two-stop case of `sk_seg`.) Header: lit, fade, transparentShadow, flipUV false, instanced, requires color+uv0; the instanced vertex block is the one in 2.1 (plus the normal line).

### Example B: zen `pen_W_mat` (subsurface, opaque, doubleSided, rim); compile-checked
File: `materials-ref/templates/zen_subsurface_pen_W.mat`. The manifest links baseColor and emissive to `mix`; the compiler prunes unreachable nodes, so only emissive_map (n0, image uv0 direct), emissive_factor (n1 colour), emissive_multiply (n2, multiply), color_correction (n3), transform (n4, rotation z -90), gradient_generator (n5, linear, clamp), gradient (n6), mix (n7, blend mix, bg = n3, fg = n6) survive. Core:
```glsl
vec4 tex = texture(materialParams_tride_images_0, vec3(uv0, materialParams.n0_layer));
vec4 n0 = vec4(sk_img(tex.rgb, n0_invert, n0_power), tex.a);
vec4 n2 = sk_mix(n0, vec4(materialParams.n1_color, 1.0), materialParams.n2_mix, true);
vec4 n3 = sk_cc(n2, n3_brightness, n3_invert, n3_hue, n3_saturation, n3_gamma, n3_contrast, n3_gain, n3_exposure, n3_mask);
vec2 t4 = sk_xf2(vec2(uv0.x, 1.0 - uv0.y), n4_scale, n4_rotation, n4_translation);
float g5 = sk_gen_post(sk_rep(t4.x, n5_repetition, false), n5_gamma, n5_invert);
vec4 n6 = vec4(sk_seg(sk_luma(vec3(g5)), n6_p0, n6_c0, n6_p1, n6_c1, false), 1.0);
vec4 n7 = sk_mix(n3, n6, n7_mix, false);
vec3 rgb = max(n7.rgb, vec3(0.0));
vec4 base = vec4(rgb, baseColorFactor.a * n7.a) * getColor();
float k = 1.0 - clamp(diffuseTransmission, 0.0, 1.0);
material.baseColor = vec4(base.rgb * k, base.a);
material.emissive  = vec4(rgb * emissiveStrength + rimColor * pow(max(1.0 - NoV, 0.0), max(rimPower, 0.001)), 0.0);
material.thickness = k; material.subsurfacePower = 12.234; material.subsurfaceColor = diffuseTransmissionColor;
```
(uniform names above are shown without the `materialParams.` prefix for brevity; the file has them in full.)

### Notes for the generator
- Premultiply only for `fade`; for `add` leave baseColor straight and set `postLightingColor`.
- Emissive never takes the vertex colour; baseColor always does.
- Keep unused uniforms (polygonSides, levels): they are in Tride's table and costless.
- `texture()` in matc 1.81 injects a LOD-bias argument; Tride's output has none. If exact mip selection matters, probe it.
- `doubleSided` is a Filament flag; do not implement flipping in the node code.
