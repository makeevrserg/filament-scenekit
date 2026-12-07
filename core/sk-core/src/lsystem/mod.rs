mod derive;
mod grammar;
mod mesh;
mod num;
mod recipe;
mod turtle;

pub use mesh::{Geometry, Group};
pub use recipe::{CurveSettings, ModuleBinding, Pen, PenSection, Pulse, Recipe, Render, Ruffle, Values};
pub use turtle::Frame;

use std::collections::HashMap;

use derive::{DeriveInput, Derived};
use grammar::Grammar;

use crate::math::{Mat4, Quat, Vec3};
use crate::scene::{GeneratorOutput, ModuleOutput};

#[derive(Default)]
pub struct LSystem {
    source: (String, String, Vec<String>),
    grammar: Option<Result<Grammar, String>>,
    derived: Option<(u32, Vec<u64>, Derived)>,
    key: Vec<u64>,
    epoch: u64,
    frames: Vec<Frame>,
    geometry: Geometry,
}

impl LSystem {
    pub fn update(&mut self, recipe: &Recipe) -> bool {
        let names: Vec<String> = recipe.params.keys().cloned().collect();
        let source = (recipe.premise.clone(), recipe.rules.clone(), names);
        if self.grammar.is_none() || self.source != source {
            self.grammar = Some(Grammar::parse(&source.0, &source.1, &source.2));
            self.source = source;
            self.derived = None;
            self.key.clear();
        }
        let key = recipe_key(recipe);
        if key == self.key {
            return false;
        }
        self.key = key;
        self.epoch += 1;
        let Some(Ok(grammar)) = &self.grammar else {
            self.frames.clear();
            self.geometry = Geometry::default();
            return true;
        };
        let params: Vec<f64> = recipe.params.values().copied().collect();
        let generations = recipe.growth.max(0.0).floor() as u32;
        let derive_key: Vec<u64> = params.iter().map(|p| p.to_bits()).chain([recipe.values.seed]).collect();
        let fresh = !matches!(&self.derived, Some((g, k, _)) if *g == generations && *k == derive_key);
        if fresh {
            let derived = derive::derive(&DeriveInput {
                grammar,
                generations,
                growth: recipe.growth,
                seed: recipe.values.seed,
                params: &params,
                values: [recipe.values.step, recipe.values.angle, recipe.values.scale],
            });
            self.derived = Some((generations, derive_key, derived));
        }
        let Some((_, _, derived)) = &self.derived else { return true };
        let is_module = |c: char| recipe.modules.keys().any(|k| k.starts_with(c));
        let is_pen = |c: char| recipe.pens.keys().any(|k| k.starts_with(c));
        let drawing = turtle::interpret(&turtle::TurtleInput {
            grammar,
            derived,
            values: &recipe.values,
            growth: recipe.growth,
            params: &params,
            is_module: &is_module,
            is_pen: &is_pen,
        });
        mesh::build(recipe, &drawing, &mut self.geometry);
        self.frames = drawing.frames;
        true
    }

    pub fn error(&self) -> Option<&str> {
        match &self.grammar {
            Some(Err(e)) => Some(e),
            _ => None,
        }
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    pub fn geometry(&self) -> &Geometry {
        &self.geometry
    }
}

fn recipe_key(recipe: &Recipe) -> Vec<u64> {
    let v = &recipe.values;
    let r = &recipe.render;
    let mut key: Vec<u64> = [
        recipe.growth,
        v.angle,
        v.step,
        v.scale,
        v.tropism,
        v.randomness,
        v.move_multiplier,
        v.angle_multiplier,
        v.scale_multiplier,
        r.start,
        r.end,
        r.offset,
        f64::from(r.radial),
    ]
    .iter()
    .map(|x| x.to_bits())
    .collect();
    key.push(v.seed);
    key.extend(recipe.params.values().map(|p| p.to_bits()));
    for pen in recipe.pens.values() {
        let s = &pen.section;
        key.extend([pen.width, s.fold, s.ruffle.amplitude, s.ruffle.waves, s.ruffle.phase].map(f64::to_bits));
    }
    key
}

pub(crate) fn evaluate_all(manifest: &crate::manifest::Manifest, systems: &mut HashMap<String, LSystem>) -> Vec<GeneratorOutput> {
    let mut outputs = Vec::new();
    for def in manifest.generators.iter().filter(|g| g.kind == "lsystem") {
        let Some(node) = manifest.nodes.iter().find(|n| n.generator.as_deref() == Some(def.id.as_str())) else { continue };
        let system = systems.entry(def.id.clone()).or_default();
        system.update(&def.lsystem);
        let modules = def
            .lsystem
            .modules
            .iter()
            .map(|(symbol, binding)| {
                let c = symbol.chars().next().unwrap_or(' ');
                let transforms: Vec<[f32; 16]> = system
                    .frames
                    .iter()
                    .filter(|f| f.symbol == c)
                    .map(|f| {
                        let rotation = if binding.align == "world" { Quat::IDENTITY } else { frame_rotation(f) };
                        Mat4::from_trs(f.position, rotation, f.scale).0
                    })
                    .collect();
                let colors = vec![[1.0; 4]; transforms.len()];
                ModuleOutput { symbol: symbol.clone(), datablock: binding.datablock.clone(), transforms, colors }
            })
            .collect();
        outputs.push(GeneratorOutput { id: def.id.clone(), node: node.uid.clone(), modules });
    }
    outputs
}

pub(crate) fn module_layout(
    distribution: &crate::manifest::ModulesDistribution,
    systems: &HashMap<String, LSystem>,
) -> Vec<(Vec3, Quat)> {
    let Some(system) = systems.get(&distribution.generator) else { return Vec::new() };
    let mut candidates: Vec<&Frame> =
        system.frames.iter().filter(|f| distribution.symbols.iter().any(|s| s.starts_with(f.symbol))).collect();
    let count = (distribution.count as usize).min(candidates.len());
    for i in 0..count {
        let j = i + ((crate::noise::hash01(distribution.seed, i as u64, 0x6d0d) * (candidates.len() - i) as f32) as usize)
            .min(candidates.len() - i - 1);
        candidates.swap(i, j);
    }
    candidates.truncate(count);
    candidates.iter().map(|f| (f.position, frame_rotation(f))).collect()
}

fn frame_rotation(frame: &Frame) -> Quat {
    let y = frame.heading;
    let z = frame.up;
    let x = crate::math::cross(y, z);
    quat_from_basis(x, y, z)
}

fn quat_from_basis(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    let (m00, m11, m22) = (x[0], y[1], z[2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quat { w: 0.25 * s, x: (y[2] - z[1]) / s, y: (z[0] - x[2]) / s, z: (x[1] - y[0]) / s }
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        Quat { w: (y[2] - z[1]) / s, x: 0.25 * s, y: (y[0] + x[1]) / s, z: (z[0] + x[2]) / s }
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        Quat { w: (z[0] - x[2]) / s, x: (y[0] + x[1]) / s, y: 0.25 * s, z: (z[1] + y[2]) / s }
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        Quat { w: (x[1] - y[0]) / s, x: (z[0] + x[2]) / s, y: (z[1] + y[2]) / s, z: 0.25 * s }
    };
    q.normalized()
}
