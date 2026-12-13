use crate::imgsize;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ty {
    F,
    F3,
    F4,
}

impl Ty {
    pub fn mat(self) -> &'static str {
        match self {
            Ty::F => "float",
            Ty::F3 => "float3",
            Ty::F4 => "float4",
        }
    }

    pub fn dim(self) -> usize {
        match self {
            Ty::F => 1,
            Ty::F3 => 3,
            Ty::F4 => 4,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Uniform {
    pub name: String,
    pub ty: Ty,
    pub high: bool,
    pub path: String,
    pub node: Option<String>,
    pub input: Option<String>,
    pub kind: &'static str,
    pub default: Vec<f64>,
    pub assumed: bool,
    pub extra: Option<Value>,
}

#[derive(Clone, Debug)]
pub struct Group {
    pub sampler: String,
    pub srgb: bool,
    pub width: u32,
    pub height: u32,
    pub textures: Vec<u64>,
}

pub struct Compiled {
    pub surface: Vec<Uniform>,
    pub nodes: Vec<Uniform>,
    pub groups: Vec<Group>,
    pub frag: String,
    pub vtx: Vec<String>,
    pub uv0: bool,
    pub noise: bool,
    pub vertex_octaves: bool,
    pub order: Vec<String>,
    pub slots: HashMap<&'static str, String>,
}

const NOISE_DEFAULT_OCTAVES: i64 = 5;
const MAX_OCTAVES: i64 = 16;
const VERTEX_COMPONENTS: [&str; 4] = ["x", "y", "z", "w"];

type Table = &'static [(&'static str, Ty, &'static [f64])];

const TRANSFORM: Table = &[
    ("scale", Ty::F3, &[1.0, 1.0, 1.0]),
    ("rotation", Ty::F3, &[0.0, 0.0, 0.0]),
    ("translation", Ty::F3, &[0.0, 0.0, 0.0]),
];
const IMAGE: Table = &[("layer", Ty::F, &[0.0]), ("power", Ty::F, &[1.0]), ("invert", Ty::F, &[0.0])];
const GENERATOR: Table = &[
    ("repetition", Ty::F, &[1.0]),
    ("polygonSides", Ty::F, &[6.0]),
    ("gamma", Ty::F, &[2.2]),
    ("invert", Ty::F, &[0.0]),
];
const MIX: Table = &[
    ("bg", Ty::F3, &[0.0, 0.0, 0.0]),
    ("fg", Ty::F3, &[1.0, 1.0, 1.0]),
    ("mix", Ty::F, &[0.5]),
];
const CC: Table = &[
    ("brightness", Ty::F, &[1.0]),
    ("invert", Ty::F, &[0.0]),
    ("hue", Ty::F, &[0.0]),
    ("saturation", Ty::F, &[1.0]),
    ("gamma", Ty::F, &[1.0]),
    ("contrast", Ty::F, &[0.0]),
    ("gain", Ty::F, &[1.0]),
    ("exposure", Ty::F, &[0.0]),
    ("mask", Ty::F, &[1.0]),
];
const NOISE: Table = &[
    ("power", Ty::F, &[1.0]),
    ("octaves", Ty::F, &[5.0]),
    ("omega", Ty::F, &[0.5]),
    ("lacunarity", Ty::F, &[2.0]),
    ("invert", Ty::F, &[0.0]),
    ("gamma", Ty::F, &[1.0]),
    ("contrast", Ty::F, &[0.0]),
    ("seed", Ty::F, &[0.0]),
    ("phase", Ty::F, &[0.0]),
    ("loopCells", Ty::F, &[1.0]),
    ("vertexOctaves", Ty::F, &[0.0]),
];
const RANGE: Table = &[
    ("input", Ty::F3, &[0.5, 0.5, 0.5]),
    ("inputMin", Ty::F, &[0.0]),
    ("inputMax", Ty::F, &[1.0]),
    ("outputMin", Ty::F, &[0.0]),
    ("outputMax", Ty::F, &[1.0]),
    ("levels", Ty::F, &[8.0]),
    ("clamp", Ty::F, &[1.0]),
];
const COLOR: Table = &[("color", Ty::F3, &[1.0, 1.0, 1.0])];
const NONE: Table = &[];

fn table(ty: &str) -> Table {
    match ty {
        "scenekit_transform" => TRANSFORM,
        "scenekit_image" => IMAGE,
        "scenekit_gradient_generator" => GENERATOR,
        "mix" => MIX,
        "scenekit_color_correction" => CC,
        "scenekit_noise" => NOISE,
        "scenekit_range" => RANGE,
        "scenekit_color" => COLOR,
        _ => NONE,
    }
}

pub fn f64_of(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

fn vec_of(v: &Value, n: usize) -> Option<Vec<f64>> {
    match v {
        Value::Array(a) => {
            let xs: Vec<f64> = a.iter().filter_map(f64_of).collect();
            if xs.len() >= n { Some(xs[..n].to_vec()) } else { None }
        }
        Value::Object(o) => {
            let keys = ["r", "g", "b", "a"];
            let mut xs = Vec::new();
            for key in keys.iter().take(n) {
                match o.get(*key).and_then(f64_of) {
                    Some(x) => xs.push(x),
                    None if *key == "a" => xs.push(1.0),
                    None => return None,
                }
            }
            Some(xs)
        }
        _ => None,
    }
}

pub fn read_value(v: Option<&Value>, ty: Ty, assumed: &[f64]) -> (Vec<f64>, bool) {
    let parsed = v.and_then(|v| if ty == Ty::F { f64_of(v).map(|x| vec![x]) } else { vec_of(v, ty.dim()) });
    match parsed {
        Some(x) => (x, false),
        None => (assumed.to_vec(), true),
    }
}

pub fn surface(m: &Value) -> Vec<Uniform> {
    let lit = m.get("materialType").and_then(Value::as_str) == Some("lit");
    let links = m.get("links");
    let linked = |k: &str| links.and_then(|l| l.get(k)).map(|v| v.is_string()).unwrap_or(false);
    let mut out = Vec::new();
    let mut add = |name: &str, ty: Ty, path: &str, kind: &'static str, key: Option<&Value>, assumed: &[f64]| {
        let (default, was_assumed) = read_value(key, ty, assumed);
        out.push(Uniform {
            name: name.to_string(),
            ty,
            high: false,
            path: path.to_string(),
            node: None,
            input: None,
            kind,
            default,
            assumed: was_assumed,
            extra: None,
        });
    };
    add("baseColorFactor", Ty::F4, "baseColor", "color4", m.get("baseColor"), &[1.0, 1.0, 1.0, 1.0]);
    if lit {
        add("metallicFactor", Ty::F, "metallic", "number", m.get("metallic"), &[0.0]);
        add("roughnessFactor", Ty::F, "roughness", "number", m.get("roughness"), &[0.5]);
    }
    if !linked("emissive") {
        add("emissiveFactor", Ty::F3, "emissive", "color", m.get("emissive"), &[0.0, 0.0, 0.0]);
    }
    add("emissiveStrength", Ty::F, "emissiveStrength", "number", m.get("emissiveStrength"), &[1.0]);
    if lit {
        if let Some(rim) = m.get("rim") {
            add("rimColor", Ty::F3, "rim/color", "color", rim.get("color"), &[0.0, 0.0, 0.0]);
            add("rimPower", Ty::F, "rim/power", "number", rim.get("power"), &[1.0]);
        }
        if m.get("diffuseTransmission").is_some() {
            add("diffuseTransmission", Ty::F, "diffuseTransmission", "number", m.get("diffuseTransmission"), &[0.0]);
            add(
                "diffuseTransmissionColor",
                Ty::F3,
                "diffuseTransmissionColor",
                "color",
                m.get("diffuseTransmissionColor"),
                &[1.0, 1.0, 1.0],
            );
        }
        if m.get("transmission").is_some() {
            add("transmissionFactor", Ty::F, "transmission", "number", m.get("transmission"), &[0.0]);
            add("ior", Ty::F, "ior", "number", m.get("ior"), &[1.5]);
        }
        if linked("bump") {
            add("bumpHeight", Ty::F, "bumpHeight", "number", m.get("bumpHeight"), &[1.0]);
        }
    }
    out
}

struct G<'a> {
    nodes: &'a Map<String, Value>,
    manifest: &'a Value,
    root: Option<&'a Path>,
    order: Vec<String>,
    idx: HashMap<String, usize>,
    seen: HashSet<String>,
    uniforms: Vec<Uniform>,
    code: Vec<String>,
    vtx: Vec<String>,
    vtx_count: usize,
    groups: Vec<Group>,
    pending: Vec<(usize, usize, u64)>,
    uv0: bool,
    noise: bool,
    vertex_octaves: bool,
    warnings: &'a mut Vec<String>,
}

fn p(k: usize, name: &str) -> String {
    format!("materialParams.n{}_{}", k, name)
}

impl<'a> G<'a> {
    fn link(&self, n: &Value, key: &str) -> Option<String> {
        let t = n.get("links")?.get(key)?.as_str()?;
        if self.nodes.contains_key(t) { Some(t.to_string()) } else { None }
    }

    fn var(&self, id: &str) -> String {
        match self.idx.get(id) {
            Some(k) => format!("n{}", k),
            None => "vec4(0.0)".to_string(),
        }
    }

    fn warn(&mut self, s: String) {
        self.warnings.push(s);
    }

    fn is_animated(&self, node: &str, input: &str) -> bool {
        let path = format!("nodes/{}/inputs/{}", node, input);
        ["timelines", "bindingsGraph", "scene"].iter().any(|key| self.manifest.get(*key).is_some_and(|section| section.to_string().contains(&path)))
    }

    fn static_octaves(&self, id: &str, node: &Value, input: &str) -> Option<i64> {
        if self.link(node, input).is_some() || self.is_animated(id, input) {
            return None;
        }
        let value = node.pointer(&format!("/inputs/{}", input)).and_then(f64_of)?;
        Some((value + 0.5).floor() as i64)
    }

    fn turbulence_vertex_octaves(&self, id: &str, node: &Value) -> Option<usize> {
        let octaves = self.static_octaves(id, node, "octaves").unwrap_or(NOISE_DEFAULT_OCTAVES).clamp(1, MAX_OCTAVES);
        let vertex = self.static_octaves(id, node, "vertexOctaves")?.clamp(0, MAX_OCTAVES);
        let count = vertex.min(octaves) as usize;
        let octaves_fixed = self.link(node, "octaves").is_none() && !self.is_animated(id, "octaves");
        (octaves_fixed && count > 0 && self.vtx_count + count <= VERTEX_COMPONENTS.len()).then_some(count)
    }

    fn vertex_covers_fragment(&self, id: &str, node: &Value) -> bool {
        let octaves = self.static_octaves(id, node, "octaves").unwrap_or(NOISE_DEFAULT_OCTAVES).clamp(1, MAX_OCTAVES);
        let vertex = self.static_octaves(id, node, "vertexOctaves").map(|value| value.clamp(0, MAX_OCTAVES));
        let octaves_fixed = self.link(node, "octaves").is_none() && !self.is_animated(id, "octaves");
        octaves_fixed && vertex.is_some_and(|vertex| vertex >= octaves)
    }

    fn visit(&mut self, id: &str) -> Result<(), String> {
        if self.seen.contains(id) {
            return Ok(());
        }
        self.seen.insert(id.to_string());
        let node = self.nodes.get(id).ok_or_else(|| format!("missing node {}", id))?.clone();
        let ty = node.get("type").and_then(Value::as_str).unwrap_or("").to_string();
        let order_links: &[&str] = match ty.as_str() {
            "scenekit_image" | "scenekit_gradient_generator" | "scenekit_noise" => &["transform"],
            "scenekit_gradient" => &["texture"],
            "mix" => &["bg", "fg", "mix"],
            "scenekit_color_correction" | "scenekit_range" => &["input"],
            _ => &[],
        };
        for l in order_links {
            if let Some(t) = self.link(&node, l) {
                self.visit(&t)?;
            }
        }
        let k = self.order.len();
        self.order.push(id.to_string());
        self.idx.insert(id.to_string(), k);
        self.register(id, k, &ty, &node);
        self.emit(id, k, &ty, &node)
    }

    fn register(&mut self, id: &str, k: usize, ty: &str, node: &Value) {
        if ty == "scenekit_gradient" {
            for (i, s) in self.stops(node).iter().enumerate() {
                let (pos, col) = s;
                self.uniforms.push(Uniform {
                    name: format!("n{}_p{}", k, i),
                    ty: Ty::F,
                    high: false,
                    path: format!("nodes/{}/inputs/gradient/stops/{}/position", id, i),
                    node: Some(id.to_string()),
                    input: Some("gradient".to_string()),
                    kind: "number",
                    default: vec![*pos],
                    assumed: false,
                    extra: None,
                });
                self.uniforms.push(Uniform {
                    name: format!("n{}_c{}", k, i),
                    ty: Ty::F3,
                    high: false,
                    path: format!("nodes/{}/inputs/gradient/stops/{}/color", id, i),
                    node: Some(id.to_string()),
                    input: Some("gradient".to_string()),
                    kind: "color",
                    default: col.clone(),
                    assumed: false,
                    extra: None,
                });
            }
            return;
        }
        for (name, uty, assumed) in table(ty) {
            if self.link(node, name).is_some() {
                continue;
            }
            let given = node.get("inputs").and_then(|i| i.get(*name));
            if *name == "vertexOctaves" && given.is_none() {
                continue;
            }
            let (default, was_assumed) = read_value(given, *uty, assumed);
            let (path, kind) = if ty == "scenekit_image" && *name == "layer" {
                (format!("nodes/{}/inputs/texture", id), "layer")
            } else {
                (format!("nodes/{}/inputs/{}", id, name), if *uty == Ty::F { "number" } else { "vec3" })
            };
            self.uniforms.push(Uniform {
                name: format!("n{}_{}", k, name),
                ty: *uty,
                high: ty == "scenekit_noise",
                path,
                node: Some(id.to_string()),
                input: Some(name.to_string()),
                kind,
                default,
                assumed: was_assumed && kind != "layer",
                extra: None,
            });
        }
    }

    fn stops(&self, node: &Value) -> Vec<(f64, Vec<f64>)> {
        let mut out: Vec<(f64, Vec<f64>)> = Vec::new();
        let given = node.pointer("/inputs/gradient/stops").and_then(Value::as_array);
        match given {
            Some(arr) => {
                for s in arr {
                    let pos = s.get("position").and_then(f64_of).unwrap_or(0.0);
                    let col = s.get("color").and_then(|c| vec_of(c, 3)).unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
                    out.push((pos, col));
                }
            }
            None => {
                out.push((0.0, vec![0.0, 0.0, 0.0]));
                out.push((1.0, vec![1.0, 1.0, 1.0]));
            }
        }
        out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        out
    }

    fn xf(&self, node: &Value) -> Option<usize> {
        let t = self.link(node, "transform")?;
        if self.nodes.get(&t)?.get("type").and_then(Value::as_str) != Some("scenekit_transform") {
            return None;
        }
        self.idx.get(&t).copied()
    }

    fn xf3(&self, node: &Value, raw: &str) -> String {
        match self.xf(node) {
            Some(t) => format!(
                "sk_xf3({}, {}, {}, {})",
                raw,
                p(t, "scale"),
                p(t, "rotation"),
                p(t, "translation")
            ),
            None => raw.to_string(),
        }
    }

    fn uv(&mut self, k: usize, node: &Value) -> (String, String) {
        self.uv0 = true;
        match self.xf(node) {
            Some(t) => {
                self.code.push(format!(
                    "        vec2 t{k} = sk_xf2(vec2(getUV0().x, 1.0 - getUV0().y), {}, {}, {});",
                    p(t, "scale"),
                    p(t, "rotation"),
                    p(t, "translation"),
                    k = k
                ));
                (format!("vec2(t{k}.x, 1.0 - t{k}.y)", k = k), format!("t{}.x", k))
            }
            None => ("getUV0()".to_string(), "getUV0().x".to_string()),
        }
    }

    fn image_size(&mut self, tex: u64) -> (u32, u32) {
        let uri = self
            .manifest
            .pointer(&format!("/textures/{}/source", tex))
            .and_then(Value::as_u64)
            .and_then(|s| self.manifest.pointer(&format!("/images/{}/uri", s)))
            .and_then(Value::as_str)
            .map(String::from);
        let dims = match (&uri, self.root) {
            (Some(u), Some(r)) => imgsize::read(&r.join(u)),
            _ => None,
        };
        match dims {
            Some(d) => d,
            None => {
                self.warn(format!("image size unknown for texture {} ({:?}); grouping by colour space only", tex, uri));
                (0, 0)
            }
        }
    }

    fn emit(&mut self, id: &str, k: usize, ty: &str, node: &Value) -> Result<(), String> {
        let input_str = |key: &str| node.pointer(&format!("/inputs/{}", key)).and_then(Value::as_str).map(String::from);
        match ty {
            "scenekit_transform" => {}
            "scenekit_color" => {
                self.code.push(format!("        vec4 n{} = vec4({}, 1.0);", k, p(k, "color")));
            }
            "scenekit_image" => {
                let tex = node.pointer("/inputs/texture/texture").and_then(Value::as_u64).unwrap_or(0);
                let srgb = input_str("colorSpace").as_deref() != Some("linear");
                let (w, h) = self.image_size(tex);
                let gi = match self.groups.iter().position(|g| g.srgb == srgb && g.width == w && g.height == h) {
                    Some(i) => i,
                    None => {
                        let n = self.groups.len();
                        self.groups.push(Group {
                            sampler: format!("scenekit_images_{}", n),
                            srgb,
                            width: w,
                            height: h,
                            textures: Vec::new(),
                        });
                        n
                    }
                };
                if !self.groups[gi].textures.contains(&tex) {
                    self.groups[gi].textures.push(tex);
                }
                let lname = format!("n{}_layer", k);
                if let Some(ui) = self.uniforms.iter().position(|u| u.name == lname) {
                    self.pending.push((ui, gi, tex));
                }
                let (uv, _) = self.uv(k, node);
                self.code.push(format!(
                    "        vec4 s{k} = texture(materialParams_scenekit_images_{g}, vec3({uv}, {layer}));\n        vec4 n{k} = vec4(sk_img(s{k}.rgb, {inv}, {pw}), s{k}.a);",
                    k = k,
                    g = gi,
                    uv = uv,
                    layer = p(k, "layer"),
                    inv = p(k, "invert"),
                    pw = p(k, "power")
                ));
            }
            "scenekit_gradient_generator" => {
                let gtype = input_str("gradientType").unwrap_or_else(|| "linear".to_string());
                let mode = input_str("repetitionMode").unwrap_or_else(|| "clamp".to_string());
                if mode != "clamp" && mode != "mirror" {
                    self.warn(format!("{}: repetitionMode {} treated as clamp", id, mode));
                }
                let (uv, x) = self.uv(k, node);
                let v = match gtype.as_str() {
                    "radial" => format!("sk_gen_radial({})", uv),
                    "polygonal" => format!("sk_gen_polygon({}, {})", uv, p(k, "polygonSides")),
                    "linear" => x,
                    other => {
                        self.warn(format!("{}: gradientType {} treated as linear", id, other));
                        x
                    }
                };
                self.code.push(format!(
                    "        float g{k} = sk_gen_post(sk_rep({v}, {rep}, {mirror}), {gamma}, {inv});\n        vec4 n{k} = vec4(vec3(g{k}), 1.0);",
                    k = k,
                    v = v,
                    rep = p(k, "repetition"),
                    mirror = mode == "mirror",
                    gamma = p(k, "gamma"),
                    inv = p(k, "invert")
                ));
            }
            "scenekit_gradient" => {
                let stops = self.stops(node);
                let smooth = input_str("interpolation").as_deref() == Some("smooth");
                let tv = match self.link(node, "texture") {
                    Some(t) => format!("sk_luma({}.rgb)", self.var(&t)),
                    None => "0.0".to_string(),
                };
                self.code.push(format!("        float t{} = {};", k, tv));
                if stops.is_empty() {
                    self.code.push(format!("        vec3 c{} = vec3(0.0);", k));
                } else {
                    self.code.push(format!("        vec3 c{} = {};", k, p(k, "c0")));
                    for i in 1..stops.len() {
                        self.code.push(format!(
                            "        c{k} = sk_step(t{k}, c{k}, {}, {}, {}, {});",
                            p(k, &format!("p{}", i - 1)),
                            p(k, &format!("p{}", i)),
                            p(k, &format!("c{}", i)),
                            smooth,
                            k = k
                        ));
                    }
                }
                self.code.push(format!("        vec4 n{k} = vec4(c{k}, 1.0);", k = k));
            }
            "mix" => {
                let blend = input_str("blend").unwrap_or_else(|| "mix".to_string());
                if blend != "mix" && blend != "multiply" {
                    self.warn(format!("{}: blend {} treated as mix", id, blend));
                }
                let side = |g: &G, key: &str| match g.link(node, key) {
                    Some(t) => g.var(&t),
                    None => format!("vec4({}, 1.0)", p(k, key)),
                };
                let bg = side(self, "bg");
                let fg = side(self, "fg");
                let amount = match self.link(node, "mix") {
                    Some(t) => format!("sk_luma({}.rgb)", self.var(&t)),
                    None => p(k, "mix"),
                };
                self.code.push(format!(
                    "        vec4 n{} = sk_mix({}, {}, {}, {});",
                    k,
                    bg,
                    fg,
                    amount,
                    blend == "multiply"
                ));
            }
            "scenekit_color_correction" => {
                let inp = match self.link(node, "input") {
                    Some(t) => self.var(&t),
                    None => "vec4(0.0, 0.0, 0.0, 1.0)".to_string(),
                };
                let args: Vec<String> = ["brightness", "invert", "hue", "saturation", "gamma", "contrast", "gain", "exposure", "mask"]
                    .iter()
                    .map(|n| p(k, n))
                    .collect();
                self.code.push(format!("        vec4 n{} = sk_cc({}, {});", k, inp, args.join(", ")));
            }
            "scenekit_range" => {
                let x = match self.link(node, "input") {
                    Some(t) => format!("{}.rgb", self.var(&t)),
                    None => p(k, "input"),
                };
                let smooth = input_str("interpolation").as_deref() == Some("smoothstep");
                self.code.push(format!(
                    "        vec4 n{} = vec4(sk_range({}, {}, {}, {}, {}, {}, {}), 1.0);",
                    k,
                    x,
                    p(k, "inputMin"),
                    p(k, "inputMax"),
                    p(k, "outputMin"),
                    p(k, "outputMax"),
                    p(k, "clamp"),
                    smooth
                ));
            }
            "scenekit_noise" => {
                self.noise = true;
                let turb = input_str("noiseType").as_deref() == Some("turbulence");
                let pos_f = self.xf3(node, "variable_skPos.xyz");
                let pos_v = self.xf3(node, "getPosition().xyz");
                let args = |g: &str| -> String {
                    format!(
                        "{}, {}, {}, {}, {}, {}, {}, {}",
                        g,
                        p(k, "seed"),
                        p(k, "phase"),
                        p(k, "loopCells"),
                        p(k, "octaves"),
                        p(k, "omega"),
                        p(k, "lacunarity"),
                        turb
                    )
                };
                let hoisted = if turb { self.turbulence_vertex_octaves(id, node) } else { None };
                let has_vertex = node.pointer("/inputs/vertexOctaves").is_some() && self.vtx_count < VERTEX_COMPONENTS.len();
                if node.pointer("/inputs/vertexOctaves").is_some() && self.vtx_count >= VERTEX_COMPONENTS.len() {
                    self.warn(format!("{}: more than 4 vertex noise nodes; evaluating in the fragment stage", id));
                }
                if let Some(count) = hoisted {
                    let first = self.vtx_count;
                    self.vtx_count += count;
                    self.vertex_octaves = true;
                    let mut terms: Vec<String> = Vec::new();
                    for octave in 0..count {
                        let comp = VERTEX_COMPONENTS[first + octave];
                        self.vtx.push(format!(
                            "        material.skVtx.{} = skm_noise_octave({}, {}, {}, {}, {}, {});",
                            comp,
                            pos_v,
                            p(k, "seed"),
                            p(k, "phase"),
                            p(k, "loopCells"),
                            p(k, "lacunarity"),
                            octave
                        ));
                        terms.push(format!("sk_turbulence_term(sk_octave_amp({}, {}), variable_skVtx.{})", p(k, "omega"), octave, comp));
                    }
                    let rest = if count < self.static_octaves(id, node, "octaves").unwrap_or(NOISE_DEFAULT_OCTAVES).clamp(1, MAX_OCTAVES) as usize {
                        format!(" + sk_fbm_acc({}, {}, 16)", args(&pos_f), count)
                    } else {
                        String::new()
                    };
                    self.code.push(format!("        float a{} = {}{};", k, terms.join(" + "), rest));
                } else if has_vertex {
                    let comp = VERTEX_COMPONENTS[self.vtx_count];
                    self.vtx_count += 1;
                    self.vtx.push(format!(
                        "        material.skVtx.{} = sk_fbm_acc({}, 0, sk_vertex_octaves({}, {}));",
                        comp,
                        args(&pos_v),
                        p(k, "vertexOctaves"),
                        p(k, "octaves")
                    ));
                    if self.vertex_covers_fragment(id, node) {
                        self.code.push(format!("        float a{k} = variable_skVtx.{};", comp, k = k));
                    } else {
                        self.code.push(format!(
                            "        int nv{k} = sk_vertex_octaves({}, {});\n        float a{k} = variable_skVtx.{} + sk_fbm_acc({}, nv{k}, 16);",
                            p(k, "vertexOctaves"),
                            p(k, "octaves"),
                            comp,
                            args(&pos_f),
                            k = k
                        ));
                    }
                } else {
                    self.code.push(format!("        float a{} = sk_fbm_acc({}, 0, 16);", k, args(&pos_f)));
                }
                self.code.push(format!(
                    "        float v{k} = sk_noise_post(a{k} / sqrt(sk_fbm_ss({}, {})), {}, {}, {}, {}, {});\n        vec4 n{k} = vec4(vec3(v{k}), 1.0);",
                    p(k, "octaves"),
                    p(k, "omega"),
                    p(k, "gamma"),
                    p(k, "contrast"),
                    p(k, "invert"),
                    p(k, "power"),
                    turb,
                    k = k
                ));
            }
            other => return Err(format!("{}: unsupported node type {}", id, other)),
        }
        Ok(())
    }
}

pub fn compile(
    m: &Value,
    manifest: &Value,
    root: Option<&Path>,
    warnings: &mut Vec<String>,
) -> Result<Compiled, String> {
    let empty = Map::new();
    let nodes = m.get("nodes").and_then(Value::as_object).unwrap_or(&empty);
    let mut g = G {
        nodes,
        manifest,
        root,
        order: Vec::new(),
        idx: HashMap::new(),
        seen: HashSet::new(),
        uniforms: Vec::new(),
        code: Vec::new(),
        vtx: Vec::new(),
        vtx_count: 0,
        groups: Vec::new(),
        pending: Vec::new(),
        uv0: false,
        noise: false,
        vertex_octaves: false,
        warnings,
    };
    let mut slots: HashMap<&'static str, String> = HashMap::new();
    for slot in ["baseColor", "emissive", "bump", "opacity"] {
        let target = m.pointer(&format!("/links/{}", slot)).and_then(Value::as_str);
        if let Some(t) = target {
            if nodes.contains_key(t) {
                g.visit(t)?;
                slots.insert(slot, g.var(t));
            } else {
                g.warn(format!("slot {} links to missing node {}", slot, t));
            }
        }
    }
    for gr in g.groups.iter_mut() {
        gr.textures.sort_unstable();
    }
    let pending = g.pending.clone();
    for (ui, gi, tex) in pending {
        let layer = g.groups[gi].textures.iter().position(|t| *t == tex).unwrap_or(0);
        let sampler = g.groups[gi].sampler.clone();
        let u = &mut g.uniforms[ui];
        u.default = vec![layer as f64];
        u.extra = Some(serde_json::json!({ "texture": tex, "group": gi, "sampler": sampler }));
    }
    Ok(Compiled {
        surface: surface(m),
        nodes: g.uniforms,
        groups: g.groups,
        frag: g.code.join("\n"),
        vtx: g.vtx,
        uv0: g.uv0,
        noise: g.noise,
        vertex_octaves: g.vertex_octaves,
        order: g.order,
        slots,
    })
}
