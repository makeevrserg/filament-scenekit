# Authoring model: Tride blocks as Godot nodes and resources

The Godot scene is the source of truth for designers. The exporter writes scene.json v2, a subset of Tride manifest v8 with the same field names (see TRIDE-SEMANTICS.md, MATERIALS.md). Every block is a GDScript @tool data node or resource with inspector properties. Evaluation and the editor preview come from the Rust core (SKCore GDExtension); no GDScript evaluates anything. Everything below was checked to be creatable through the godot-ai MCP: Node3D + script assign, nested custom resources via {"__class__": ...}, bezier/value tracks on script properties and nested resource paths.

## Scene tree (manifest "nodes")
| Tride node kind | Godot node | Inline definition (manifest section on export) |
|---|---|---|
| group | Node3D (plain) | - |
| mesh | SKMesh (Node3D) | datablock: SKDatablock resource (SKSphere {radius, segments, topology}, SKPlane {...}, SKImportedMesh {ArrayMesh from .glb/.obj import}); material: SKMaterial (shared resource => shared material id) |
| cloner | SKCloner (Node3D) | generators[]: distribution (grid count/size, radial count/radius/plane/start/end/offset/align), select, seed, sources = child SKMesh nodes in order (Array[NodePath], default: children), effectors = Array[SKEffectorRef {node: NodePath, enabled}] |
| effector | SKEffector (Node3D) | effectors[]: type enum (plain, random, attract, pushApart, curl, step) + params per type (dynamic inspector list), fields = Array[SKFieldRef {node, enabled, opacity, blend, value, color, direction}], clampFields, color |
| field | SKField (Node3D) | fields[]: shape (sphere radius / linear length+axis / random mode+noise), remap (SKRemap: enabled strength invert innerOffset min max minMaxMode clampMin clampMax multiplier contour Curve), clipToShape, direction, colorRemap |
| lsystem | SKLSystem (Node3D) | generators[] kind lsystem: premise, rules text, values, pens, modules, pulse, growth |
| light | SKLight (Node3D) | lights[]: lightType point/directional/spot, color, intensity, range, cone angles; preview spawns a native Light3D child |
| camera | Camera3D (native) + SKCameraExtra props via script | cameras[]: yfov = deg_to_rad(fov), znear, zfar, aperture/focus if used |
| deformer | SKDeformer (Node3D) | deformers[]: bend params |

Node uid: each SK node has an exported `uid` (auto UUID on creation, kept on duplicate as new). Euler rotation in Godot (rotation, YXZ default) is exported as a quaternion; set rotation_order to XYZ on SK nodes to mirror Tride's rotationEuler.

## Root: SKScene (Node3D)
- bindings: Array[SKBinding {id, kind number/bool/trigger/enum, default, min, max, options, doc}]
- events: Array[SKEvent {id, payloadFields}]
- state_machine: Array[SKLayer {id, name, weight, blendMode, initial_state, states: Array[SKState {id, name, clip (AnimationPlayer clip name), speed, loopMode, timeSource (formula text), onEnter actions}], transitions: Array[SKTransition {from, to, when: Array[SKCondition {kind fired/comparison/expression, binding, op, value, expression}], exitTime {kind time/percent, value}, duration, pauseWhenExiting, actions}]}]
- bindings_graph: SKGraph {nodes: Array[SKGraphNode {id, type input/formula/smooth/switch/threshold/compare/counter/math/range/value/property/result, params (type-specific dynamic props), inputs: Dictionary port -> "node_id.port"}]}
- render: SKRenderSettings (bloom, fog, vignette, toneMapping, antiAliasing, dithering, exposure, ... as in renderSettings), environment: SKEnvironment (color background / IBL ktx + intensity + rotation)
- active_camera: NodePath; animation_player: NodePath

## Timelines
One AnimationPlayer clip per Tride timeline (name = timeline id, length = duration, loop_mode linear for loop). One track per Tride channel:
- node TRS channel translation.x -> bezier track "Path:position:x"; rotation channels -> "Path:rotation:x" (Euler, radians); scale -> "Path:scale:x"; visible -> value track nearest.
- material input -> value/bezier track on the SKMaterial resource through the mesh: "Path/To/SKMesh:material:<param path>" (SKMaterial exposes graph inputs as dynamic properties named exactly like Tride's channel property strings).
- effector/field/generator/datablock/light/camera/render params -> track on the owning SK node property (dynamic property names = Tride property strings).
Interpolation: Tride per-key spline/bezier(+tangents)/step. Bezier tracks carry handles; a step key is exported from a key whose handle_mode is "balanced" with value-track ... (decided by WP-D after counting mixed-interpolation channels in the 4 scenes; if per-key step inside bezier channels occurs, SK keeps a per-track `step_keys` metadata array).

## Materials
SKMaterial (Resource): materialType, baseColor, metallic, roughness, emissive, emissiveStrength, alphaMode, doubleSided, rim, diffuseTransmission(+color), transmission, plus graph: nodes Array[SKMatNode {id, type (closed set of 9), inputs Dictionary, links Dictionary}]. Exporter writes materialOverrides[]; sk-matgen (Rust) generates the .mat; matc compiles .filamat. The editor preview uses a generated .gdshader approximation (same node library ported to Godot shading language).

## Preview
SKScene in the editor: on change (debounced), serialize -> SKCore.load_json -> tick to the scrubbed time -> apply node worlds and per-cloner module instances to preview MultiMeshInstance3D children (internal, not saved). "Play" button in the SKScene inspector runs the state machine with the binding values shown in the inspector; triggers are buttons. The pixel-true view is the desktop compare window (Filament), reloading the exported folder.
