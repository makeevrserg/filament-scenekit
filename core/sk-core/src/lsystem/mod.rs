mod derive;
mod grammar;
mod mesh;
mod num;
mod pulse;
mod recipe;
mod turtle;

pub use mesh::{Geometry, Group};
pub use pulse::PulseTable;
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
    derived: Option<(Vec<u64>, Derived)>,
    key: Vec<u64>,
    epoch: u64,
    drawing: turtle::Drawing,
    scratch: mesh::Scratch,
    geometry: Geometry,
    emitter: pulse::Emitter,
}

impl LSystem {
    pub fn update(&mut self, recipe: &Recipe) -> bool {
        let names: Vec<String> = recipe.params.keys().cloned().collect();
        if self.grammar.is_none() || self.source.0 != recipe.premise || self.source.1 != recipe.rules || self.source.2 != names {
            self.source = (recipe.premise.clone(), recipe.rules.clone(), names);
            self.grammar = Some(Grammar::parse(&self.source.0, &self.source.1, &self.source.2));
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
            self.drawing = turtle::Drawing::default();
            self.geometry = Geometry::default();
            return true;
        };
        let params: Vec<f64> = recipe.params.values().copied().collect();
        let generations = recipe.growth.max(0.0).ceil() as u32;
        let values = [recipe.values.step, recipe.values.angle, recipe.values.scale];
        let mut derive_key = vec![recipe.values.seed];
        if grammar.derive_uses.params {
            derive_key.extend(params.iter().map(|p| p.to_bits()));
        }
        if grammar.derive_uses.dynamic {
            derive_key.extend([recipe.growth].iter().chain(&values).map(|v| v.to_bits()));
        }
        let input = DeriveInput { grammar, generations, growth: recipe.growth, seed: recipe.values.seed, params: &params, values };
        let derived = match self.derived.take() {
            Some((k, d)) if k == derive_key && d.generation == generations => d,
            Some((k, d)) if k == derive_key => derive::derive(&input, Some(d)),
            _ => derive::derive(&input, None),
        };
        self.derived = Some((derive_key, derived));
        let Some((_, derived)) = &self.derived else { return true };
        let mut modules = [false; 128];
        let mut pens = [false; 128];
        for (table, keys) in [(&mut modules, recipe.modules.keys().collect::<Vec<_>>()), (&mut pens, recipe.pens.keys().collect())] {
            for k in keys {
                if let Some(c) = k.chars().next().filter(char::is_ascii) {
                    table[c as usize] = true;
                }
            }
        }
        let is_module = |c: char| c.is_ascii() && modules[c as usize];
        let is_pen = |c: char| c.is_ascii() && pens[c as usize];
        turtle::interpret(
            &turtle::TurtleInput {
                grammar,
                derived,
                values: &recipe.values,
                growth: recipe.growth,
                params: &params,
                is_module: &is_module,
                is_pen: &is_pen,
            },
            &mut self.drawing,
        );
        mesh::build(recipe, &self.drawing, &mut self.scratch, &mut self.geometry);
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

    pub fn pulses(&self) -> Option<&PulseTable> {
        self.emitter.table()
    }

    pub fn frames(&self) -> &[Frame] {
        &self.drawing.frames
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
        recipe.curve.tension,
        f64::from(recipe.curve.subdivisions),
        f64::from(u8::from(v.grow_angle) | u8::from(v.grow_scale) << 1 | u8::from(v.grow_move) << 2),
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

pub(crate) fn evaluate_all(manifest: &crate::manifest::Manifest, systems: &mut HashMap<String, LSystem>, time: f64) -> Vec<GeneratorOutput> {
    let mut outputs = Vec::new();
    for def in manifest.generators.iter().filter(|g| g.kind == "lsystem") {
        let Some(node) = manifest.nodes.iter().find(|n| n.generator.as_deref() == Some(def.id.as_str())) else { continue };
        let system = systems.entry(def.id.clone()).or_default();
        system.update(&def.lsystem);
        let reach = system.drawing.length;
        system.emitter.advance(def.lsystem.pulse.as_ref(), time, reach);
        let modules = def
            .lsystem
            .modules
            .iter()
            .map(|(symbol, binding)| {
                let c = symbol.chars().next().unwrap_or(' ');
                let transforms: Vec<[f32; 16]> = system
                    .drawing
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
    to_cloner: &Mat4,
) -> Vec<(Vec3, Quat, Vec3)> {
    let Some(system) = systems.get(&distribution.generator) else { return Vec::new() };
    let mut candidates: Vec<(usize, &Frame)> = system
        .drawing
        .frames
        .iter()
        .filter(|f| distribution.symbols.iter().any(|s| s.starts_with(f.symbol)))
        .enumerate()
        .collect();
    let count = distribution.count as usize;
    if count < candidates.len() {
        candidates.sort_by(|a, b| {
            let ka = crate::noise::hash01(distribution.seed, a.0 as u64, 0x6d0d);
            let kb = crate::noise::hash01(distribution.seed, b.0 as u64, 0x6d0d);
            ka.total_cmp(&kb)
        });
        candidates.truncate(count);
        candidates.sort_by_key(|c| c.0);
    }
    let m = &to_cloner.0;
    let columns = [[m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]];
    let scale = columns.map(crate::math::length);
    let basis = columns.map(|c| crate::math::normalize(c).unwrap_or([0.0; 3]));
    let rotation = quat_from_basis(basis[0], basis[1], basis[2]);
    candidates
        .iter()
        .map(|(_, f)| {
            let s = [f.scale[0] * scale[0], f.scale[1] * scale[1], f.scale[2] * scale[2]];
            (to_cloner.transform_point(f.position), rotation.mul(frame_rotation(f)), s)
        })
        .collect()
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
