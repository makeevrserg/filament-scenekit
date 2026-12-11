use crate::curve;
use crate::manifest::{Axis, Blend, Drive, Effector, Field, RandomMode, RandomShape, Remap, Shape};
use crate::math::{Mat4, Vec3, length, lerp};
use crate::noise::{Noise, hash01, seed_offset};
use crate::scene::Context;

pub(crate) struct FieldStack<'a> {
    layers: Vec<Layer<'a>>,
    clamp: bool,
}

struct Layer<'a> {
    field: &'a Field,
    to_field: Mat4,
    opacity: f32,
    blend: Blend,
    value: bool,
}

impl<'a> FieldStack<'a> {
    pub(crate) fn new(ctx: &Context<'a>, effector: &'a Effector) -> Self {
        let layers = effector
            .fields
            .iter()
            .filter(|r| r.enabled)
            .filter_map(|r| {
                let node = ctx.node_index(&r.node)?;
                let field = ctx.field(ctx.manifest.nodes[node].field.as_deref()?)?;
                Some(Layer {
                    field,
                    to_field: ctx.worlds[node].inverse_affine(),
                    opacity: r.opacity,
                    blend: r.blend,
                    value: r.value,
                })
            })
            .collect();
        Self { layers, clamp: effector.clamp_fields }
    }

    pub(crate) fn weight(&self, noise: &impl Noise, time: f64, world: Vec3, index: usize) -> f32 {
        if self.layers.is_empty() {
            return 1.0;
        }
        let mut w = 0.0;
        for layer in self.layers.iter().filter(|l| l.value) {
            let p = layer.to_field.transform_point(world);
            let Some(v) = value(layer.field, noise, time, p, index) else {
                continue;
            };
            let o = layer.opacity;
            w = match layer.blend {
                Blend::Normal | Blend::Unsupported => lerp(w, v, o),
                Blend::Add => w + v * o,
                Blend::Subtract => w - v * o,
                Blend::Multiply => lerp(w, w * v, o),
                Blend::Max => lerp(w, w.max(v), o),
                Blend::Min => lerp(w, w.min(v), o),
            };
        }
        if self.clamp { w.clamp(0.0, 1.0) } else { w }
    }
}

fn value(field: &Field, noise: &impl Noise, time: f64, p: Vec3, index: usize) -> Option<f32> {
    let raw = match &field.shape {
        Shape::Sphere(sphere) => {
            let d = length(p) / sphere.radius.max(1e-6);
            if field.clip_to_shape && d > 1.0 {
                return None;
            }
            let inner = if field.remap.enabled { field.remap.inner_offset.clamp(0.0, 1.0) } else { 0.0 };
            if d <= inner { 1.0 } else { ((1.0 - d) / (1.0 - inner).max(1e-6)).clamp(0.0, 1.0) }
        }
        Shape::Linear(linear) => {
            let c = match linear.axis {
                Axis::X => p[0],
                Axis::Y => p[1],
                Axis::Z => p[2],
            };
            (c / linear.length.max(1e-6) + 0.5).clamp(0.0, 1.0)
        }
        Shape::Random(random) => random_value(random, noise, time, p, index),
        Shape::Unsupported => return None,
    };
    Some(remap(&field.remap, raw))
}

fn remap(remap: &Remap, v: f32) -> f32 {
    if !remap.enabled {
        return v;
    }
    let mut v = if remap.contour.mode == "curve" { curve::evaluate(&remap.contour.curve, v) } else { v };
    if remap.invert {
        v = 1.0 - v;
    }
    let mut out = remap.min + v * remap.strength * (remap.max - remap.min);
    let (lo, hi) = (remap.min.min(remap.max), remap.min.max(remap.max));
    if remap.clamp_min {
        out = out.max(lo);
    }
    if remap.clamp_max {
        out = out.min(hi);
    }
    out * remap.multiplier
}

fn random_value(random: &RandomShape, noise: &impl Noise, time: f64, p: Vec3, index: usize) -> f32 {
    let t = match random.drive {
        Drive::Auto => {
            let t = time as f32 * random.animation_speed * random.time_scale;
            let period = random.loop_period * random.time_scale;
            if period > 0.0 { t.rem_euclid(period) } else { t }
        }
        Drive::Manual => 0.0,
    } + random.phase;
    match random.random_mode {
        RandomMode::Noise => {
            let frequency: Vec3 =
                std::array::from_fn(|i| random.relative_scale[i] / random.scale.max(1e-9) * random.noise.frequency);
            let offset = seed_offset(random.seed, 0xf1e1d);
            let q = std::array::from_fn(|i| p[i] * frequency[i] + offset[i].floor() + if i == 2 { t } else { 0.0 });
            0.5 + 0.5 * layered(noise, q, random.noise.octaves, random.noise.lacunarity, random.noise.omega)
        }
        RandomMode::Random | RandomMode::Unsupported => hash01(random.seed, index as u64, 0),
    }
}

fn layered(noise: &impl Noise, p: Vec3, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let (mut sum, mut norm, mut amplitude, mut frequency) = (0.0, 0.0, 1.0, 1.0);
    for octave in 0..octaves.max(1) {
        let shift = octave as f32 * 0.37;
        let q = [p[0] * frequency + shift * 1.7, p[1] * frequency + shift * 2.3, p[2] * frequency + shift * 3.1];
        sum += amplitude * noise.noise3(q);
        norm += amplitude;
        amplitude *= gain;
        frequency *= lacunarity;
    }
    if norm > 0.0 { sum / norm } else { 0.0 }
}
