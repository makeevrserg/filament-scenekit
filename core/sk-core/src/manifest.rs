use std::collections::HashMap;

use serde::Deserialize;
use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeSeed, Deserializer, Error as _, IntoDeserializer, MapAccess, Visitor};
use serde_json::value::RawValue;

use crate::math::Vec3;

const STREAMED_SECTIONS: [&str; 5] = ["nodes", "timelines", "scene", "bindingsGraph", "renderSettings"];

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Manifest {
    pub nodes: Vec<Node>,
    pub datablocks: Vec<Datablock>,
    pub generators: Vec<Generator>,
    pub effectors: Vec<Effector>,
    pub fields: Vec<Field>,
    pub deformers: Vec<crate::deformer::Deformer>,
    pub timelines: Vec<Timeline>,
    pub scene: SceneDef,
    pub bindings: Vec<BindingDef>,
    pub events: Vec<EventDef>,
    pub bindings_graph: Option<serde_json::Value>,
    pub lights: Vec<Light>,
    pub cameras: Vec<Camera>,
    pub active_camera: Option<String>,
    pub render_settings: serde_json::Value,
    pub textures: Vec<Texture>,
    pub images: Vec<Image>,
}

impl Manifest {
    pub(crate) fn parse(json: &str) -> Result<ParsedManifest<'_>, serde_json::Error> {
        ManifestSeed.deserialize(&mut serde_json::Deserializer::from_str(json))
    }
}

pub(crate) struct ParsedManifest<'de> {
    pub(crate) manifest: Manifest,
    pub(crate) sections: Sections<'de>,
}

pub(crate) struct Sections<'de> {
    spans: HashMap<String, &'de RawValue>,
}

impl<'de> Sections<'de> {
    pub(crate) fn span(&self, name: &str) -> Option<&'de RawValue> {
        self.spans.get(name).copied()
    }
}

struct ManifestSeed;

impl<'de> DeserializeSeed<'de> for ManifestSeed {
    type Value = ParsedManifest<'de>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for ManifestSeed {
    type Value = ParsedManifest<'de>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a scene manifest object")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        let mut spans = HashMap::new();
        let manifest = Manifest::deserialize(MapAccessDeserializer::new(CaptureMap { inner: map, key: None, spans: &mut spans }))?;
        Ok(ParsedManifest { manifest, sections: Sections { spans } })
    }
}

struct CaptureMap<'a, 'de, A> {
    inner: A,
    key: Option<String>,
    spans: &'a mut HashMap<String, &'de RawValue>,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for CaptureMap<'_, 'de, A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, A::Error> {
        let Some(key) = self.inner.next_key::<String>()? else { return Ok(None) };
        let value = seed.deserialize(key.as_str().into_deserializer())?;
        self.key = Some(key);
        Ok(Some(value))
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        let key = self.key.take().ok_or_else(|| A::Error::custom("manifest value without a key"))?;
        if STREAMED_SECTIONS.contains(&key.as_str()) {
            return self.inner.next_value_seed(seed);
        }
        let span: &'de RawValue = self.inner.next_value()?;
        let value = seed.deserialize(&mut serde_json::Deserializer::from_str(span.get())).map_err(A::Error::custom)?;
        self.spans.insert(key, span);
        Ok(value)
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Node {
    pub uid: String,
    pub kind: String,
    pub name: String,
    pub translation: Vec3,
    pub rotation: [f32; 4],
    pub scale: Vec3,
    pub rotation_euler: Option<Vec3>,
    pub rotation_order: Option<String>,
    pub children: Vec<usize>,
    pub visible: bool,
    pub datablock: Option<String>,
    pub light: Option<String>,
    pub camera: Option<String>,
    pub generator: Option<String>,
    pub effector: Option<String>,
    pub field: Option<String>,
    pub deformer: Option<String>,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            uid: String::new(),
            kind: String::new(),
            name: String::new(),
            translation: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            rotation_euler: None,
            rotation_order: None,
            children: Vec::new(),
            visible: true,
            datablock: None,
            light: None,
            camera: None,
            generator: None,
            effector: None,
            field: None,
            deformer: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Light {
    pub id: String,
    pub light_type: Option<String>,
    pub color: Vec<f32>,
    pub intensity: f32,
    pub range: f32,
    pub inner_cone_angle: f32,
    pub outer_cone_angle: Option<f32>,
    pub cast_shadows: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub yfov: Option<f32>,
    pub znear: Option<f32>,
    pub zfar: Option<f32>,
    pub aperture: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Texture {
    pub source: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Image {
    pub uri: Option<String>,
    pub baked: Option<String>,
    pub baked_astc: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Datablock {
    pub uid: String,
    pub name: String,
    pub procedural: Option<Procedural>,
    pub provenance: Option<Provenance>,
    pub primitives: Vec<Primitive>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Procedural {
    Sphere(ProceduralSphere),
    Plane(ProceduralPlane),
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProceduralSphere {
    pub radius: f32,
    pub segments: u32,
    pub topology: String,
}

impl Default for ProceduralSphere {
    fn default() -> Self {
        Self { radius: 0.5, segments: 16, topology: "standard".into() }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProceduralPlane {
    pub size: [f32; 2],
    pub segments: [u32; 2],
    pub orientation: String,
}

impl Default for ProceduralPlane {
    fn default() -> Self {
        Self { size: [1.0, 1.0], segments: [1, 1], orientation: "posY".into() }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Provenance {
    pub source_asset_id: String,
    pub source_node: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Primitive {
    pub topology: String,
    pub material: Option<String>,
    pub attributes: Vec<Attribute>,
    pub indices: Option<Accessor>,
    pub baked: Option<DataRef>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Attribute {
    pub semantic: Semantic,
    #[serde(flatten)]
    pub accessor: Accessor,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Semantic {
    pub kind: String,
    pub set: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Accessor {
    pub component_type: String,
    pub element_type: String,
    pub count: u32,
    pub data: Option<DataRef>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DataRef {
    pub uri: String,
    pub byte_offset: u32,
    pub byte_length: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Generator {
    pub id: String,
    pub kind: String,
    pub cloner: Option<ClonerDef>,
    #[serde(flatten)]
    pub lsystem: crate::lsystem::Recipe,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClonerDef {
    pub sources: Vec<String>,
    pub select: Select,
    pub seed: u64,
    pub distribution: Distribution,
    pub effectors: Vec<EffectorRef>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Select {
    #[default]
    Iterate,
    Random,
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase")]
pub enum Distribution {
    Grid(Grid),
    Radial(Radial),
    Modules(ModulesDistribution),
    #[default]
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Grid {
    pub count: [u32; 3],
    pub size: Vec3,
}

impl Default for Grid {
    fn default() -> Self {
        Self { count: [1; 3], size: [0.0; 3] }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ModulesDistribution {
    pub generator: String,
    pub symbols: Vec<String>,
    pub count: u32,
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Plane {
    Xy,
    #[default]
    Xz,
    Zy,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Radial {
    pub count: u32,
    pub radius: f32,
    pub plane: Plane,
    pub start: f32,
    pub end: f32,
    pub align: bool,
}

impl Default for Radial {
    fn default() -> Self {
        Self { count: 1, radius: 1.0, plane: Plane::Xz, start: 0.0, end: 360.0, align: false }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EffectorRef {
    pub node: String,
    pub enabled: bool,
}

impl Default for EffectorRef {
    fn default() -> Self {
        Self { node: String::new(), enabled: true }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Effector {
    pub id: String,
    pub params: EffectorParams,
    pub fields: Vec<FieldRef>,
    pub clamp_fields: bool,
}

impl Default for Effector {
    fn default() -> Self {
        Self { id: String::new(), params: EffectorParams::Unsupported, fields: Vec::new(), clamp_fields: true }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EffectorParams {
    Plain(Plain),
    Random(Random),
    Attract(Attract),
    PushApart(PushApart),
    Curl(Curl),
    #[default]
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Plain {
    pub strength: f32,
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: f32,
}

impl Default for Plain {
    fn default() -> Self {
        Self { strength: 1.0, position: [0.0; 3], rotation: [0.0; 3], scale: 0.0 }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Random {
    #[serde(flatten)]
    pub plain: Plain,
    pub noise: RandomNoise,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RandomNoise {
    pub scale: f32,
    pub evolution: f32,
    pub octaves: u32,
    pub loop_cells: u32,
}

impl Default for RandomNoise {
    fn default() -> Self {
        Self { scale: 1.0, evolution: 0.0, octaves: 1, loop_cells: 1 }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Attract {
    pub strength: f32,
    pub point: Vec3,
    pub target: Option<String>,
    pub spread: f32,
}

impl Default for Attract {
    fn default() -> Self {
        Self { strength: 1.0, point: [0.0; 3], target: None, spread: 0.0 }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PushApart {
    pub strength: f32,
    pub distance: f32,
    pub point: Vec3,
    pub target: Option<String>,
}

impl Default for PushApart {
    fn default() -> Self {
        Self { strength: 1.0, distance: 0.5, point: [0.0; 3], target: None }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Drive {
    Manual,
    #[default]
    #[serde(other)]
    Auto,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Curl {
    pub mode: String,
    pub scale: f32,
    pub seed: u64,
    pub octaves: u32,
    pub roughness: f32,
    pub travel: f32,
    pub loop_period: f32,
    pub time_scale: f32,
    pub drive: Drive,
    pub phase: f32,
    pub laps_min: u32,
    pub laps_max: u32,
    pub follow: f32,
    pub align: f32,
    pub align_axis: String,
    pub life: f32,
    pub birth_spread: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub phase_spread: f32,
}

impl Default for Curl {
    fn default() -> Self {
        Self {
            mode: "stream".into(),
            scale: 1.0,
            seed: 0,
            octaves: 1,
            roughness: 0.0,
            travel: 1.0,
            loop_period: 5.0,
            time_scale: 1.0,
            drive: Drive::Auto,
            phase: 0.0,
            laps_min: 1,
            laps_max: 1,
            follow: 1.0,
            align: 0.0,
            align_axis: "+y".into(),
            life: 1.0,
            birth_spread: 1.0,
            fade_in: 0.0,
            fade_out: 0.0,
            phase_spread: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Blend {
    #[default]
    Normal,
    Add,
    Subtract,
    Multiply,
    Max,
    Min,
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FieldRef {
    pub node: String,
    pub enabled: bool,
    pub opacity: f32,
    pub blend: Blend,
    pub value: bool,
}

impl Default for FieldRef {
    fn default() -> Self {
        Self { node: String::new(), enabled: true, opacity: 1.0, blend: Blend::Normal, value: true }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Field {
    pub id: String,
    pub shape: Shape,
    pub remap: Remap,
    pub clip_to_shape: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Shape {
    Sphere(SphereShape),
    Linear(LinearShape),
    Random(RandomShape),
    #[default]
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SphereShape {
    pub radius: f32,
}

impl Default for SphereShape {
    fn default() -> Self {
        Self { radius: 1.0 }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Axis {
    #[default]
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LinearShape {
    pub length: f32,
    pub axis: Axis,
}

impl Default for LinearShape {
    fn default() -> Self {
        Self { length: 1.0, axis: Axis::X }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RandomMode {
    #[default]
    Random,
    Noise,
    #[serde(other)]
    Unsupported,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RandomShape {
    pub random_mode: RandomMode,
    pub seed: u64,
    pub scale: f32,
    pub relative_scale: Vec3,
    pub animation_speed: f32,
    pub loop_period: f32,
    pub drive: Drive,
    pub phase: f32,
    pub time_scale: f32,
    pub noise: FieldNoise,
}

impl Default for RandomShape {
    fn default() -> Self {
        Self {
            random_mode: RandomMode::Random,
            seed: 0,
            scale: 1.0,
            relative_scale: [100.0; 3],
            animation_speed: 0.0,
            loop_period: 0.0,
            drive: Drive::Auto,
            phase: 0.0,
            time_scale: 0.01,
            noise: FieldNoise::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FieldNoise {
    pub octaves: u32,
    pub omega: f32,
    pub lacunarity: f32,
    pub frequency: f32,
}

impl Default for FieldNoise {
    fn default() -> Self {
        Self { octaves: 1, omega: 1.0, lacunarity: 2.0, frequency: 1.0 }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Remap {
    pub enabled: bool,
    pub strength: f32,
    pub invert: bool,
    pub inner_offset: f32,
    pub min: f32,
    pub max: f32,
    pub clamp_min: bool,
    pub clamp_max: bool,
    pub multiplier: f32,
    pub contour: Contour,
}

impl Default for Remap {
    fn default() -> Self {
        Self {
            enabled: true,
            strength: 1.0,
            invert: false,
            inner_offset: 0.0,
            min: 0.0,
            max: 1.0,
            clamp_min: false,
            clamp_max: false,
            multiplier: 1.0,
            contour: Contour::default(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Contour {
    pub mode: String,
    pub curve: Curve,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Curve {
    pub points: Vec<CurvePoint>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CurvePoint {
    pub x: f32,
    pub y: f32,
    pub interpolation: String,
    pub tangent_in: Option<[f32; 2]>,
    pub tangent_out: Option<[f32; 2]>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SceneDef {
    pub state_machines: Vec<StateMachine>,
    pub environments: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StateMachine {
    pub id: String,
    pub layers: Vec<Layer>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Layer {
    pub id: String,
    pub states: Vec<State>,
    pub transitions: Vec<Transition>,
    pub initial_state_id: String,
    pub weight: f32,
    pub blend_mode: String,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            id: String::new(),
            states: Vec::new(),
            transitions: Vec::new(),
            initial_state_id: String::new(),
            weight: 1.0,
            blend_mode: "override".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    pub id: String,
    pub clip_ref: Option<String>,
    pub speed: f32,
    pub loop_mode: String,
    pub time_source: Option<TimeSource>,
    pub on_enter: Vec<Action>,
}

impl Default for State {
    fn default() -> Self {
        Self { id: String::new(), clip_ref: None, speed: 1.0, loop_mode: "loop".into(), time_source: None, on_enter: Vec::new() }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TimeSource {
    pub kind: String,
    pub ast: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Transition {
    pub id: String,
    pub from: String,
    pub to: String,
    pub when: Vec<Condition>,
    pub exit_time: Option<ExitTime>,
    pub duration_ms: f32,
    pub pause_when_exiting: bool,
    pub interpolation: String,
    pub easing: serde_json::Value,
    pub actions: Vec<Action>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExitTime {
    pub kind: String,
    pub value: f32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Condition {
    pub kind: String,
    pub binding_id: String,
    pub op: String,
    pub value: TypedValue,
    pub ast: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Action {
    pub kind: String,
    pub binding_id: String,
    pub event_id: String,
    pub value: TypedValue,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TypedValue {
    pub kind: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BindingDef {
    pub id: String,
    pub kind: String,
    pub default: TypedValue,
    pub options: Vec<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct EventDef {
    pub id: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Timeline {
    pub id: String,
    pub duration: f32,
    pub loop_mode: String,
    pub keyed_objects: Vec<KeyedObject>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct KeyedObject {
    pub target: String,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Channel {
    pub property: String,
    pub value_kind: String,
    pub keyframes: Vec<Keyframe>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Keyframe {
    pub time: f32,
    pub value: serde_json::Value,
    pub interpolation: Option<String>,
    pub tangent_mode: Option<String>,
    pub tangent_in: Option<Tangent>,
    pub tangent_out: Option<Tangent>,
    pub broken: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Tangent {
    pub dt: f32,
    pub dv: serde_json::Value,
}
