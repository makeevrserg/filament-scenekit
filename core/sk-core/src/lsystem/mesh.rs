use super::recipe::Recipe;
use super::turtle::{Drawing, Path};
use crate::math::{Vec3, add, cross, mul, normalize};

#[derive(Debug, Clone, Default)]
pub struct Geometry {
    pub lines: bool,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Default)]
pub struct Group {
    pub material: Option<String>,
    pub start: u32,
    pub count: u32,
}

pub(crate) fn build(recipe: &Recipe, drawing: &Drawing, out: &mut Geometry) {
    out.positions.clear();
    out.normals.clear();
    out.uvs.clear();
    out.indices.clear();
    out.groups.clear();
    let mode = recipe.render.mode.as_str();
    out.lines = mode == "lines";
    if mode == "none" {
        return;
    }
    let trunk_start = out.indices.len() as u32;
    for path in drawing.paths.iter().filter(|p| p.pen.is_none() && p.points.len() >= 2) {
        if out.lines {
            lines(path, out);
        } else {
            tube(recipe, path, out);
        }
    }
    out.groups.push(Group { material: recipe.render.material.clone(), start: trunk_start, count: out.indices.len() as u32 - trunk_start });
    for (symbol, pen) in &recipe.pens {
        let Some(c) = symbol.chars().next() else { continue };
        let start = out.indices.len() as u32;
        for path in drawing.paths.iter().filter(|p| p.pen == Some(c) && p.points.len() >= 2) {
            ribbon(pen.width as f32 * recipe.values.scale as f32, path, out);
        }
        let count = out.indices.len() as u32 - start;
        if count > 0 {
            out.groups.push(Group { material: pen.material.clone(), start, count });
        }
    }
}

fn lines(path: &Path, out: &mut Geometry) {
    for pair in path.points.windows(2) {
        for p in pair {
            out.indices.push((out.positions.len() / 3) as u32);
            out.positions.extend(p.position);
        }
    }
}

fn tube(recipe: &Recipe, path: &Path, out: &mut Geometry) {
    let radial = recipe.render.radial.max(3) as usize;
    let base = (out.positions.len() / 3) as u32;
    let scale = recipe.values.scale as f32;
    let n = path.points.len();
    for (i, p) in path.points.iter().enumerate() {
        let side = normalize(cross(p.heading, p.up)).unwrap_or([1.0, 0.0, 0.0]);
        let up = cross(side, p.heading);
        let r = p.width * scale;
        for k in 0..=radial {
            let a = k as f32 / radial as f32 * std::f32::consts::TAU;
            let normal = add(mul(side, a.cos()), mul(up, a.sin()));
            out.positions.extend(add(p.position, mul(normal, r)));
            out.normals.extend(normal);
            out.uvs.extend([k as f32 / radial as f32, i as f32 / (n - 1) as f32]);
        }
    }
    let ring = radial as u32 + 1;
    for i in 0..(n as u32 - 1) {
        for k in 0..radial as u32 {
            let a = base + i * ring + k;
            let b = a + ring;
            out.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
}

fn ribbon(width: f32, path: &Path, out: &mut Geometry) {
    let base = (out.positions.len() / 3) as u32;
    let n = path.points.len();
    for (i, p) in path.points.iter().enumerate() {
        let side: Vec3 = normalize(cross(p.heading, p.up)).unwrap_or([1.0, 0.0, 0.0]);
        let half = 0.5 * width * p.width;
        for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            out.positions.extend(add(p.position, mul(side, s * half)));
            out.normals.extend(p.up);
            out.uvs.extend([k as f32, i as f32 / (n - 1) as f32]);
        }
    }
    for i in 0..(n as u32 - 1) {
        let a = base + 2 * i;
        out.indices.extend([a, a + 2, a + 1, a + 1, a + 2, a + 3]);
    }
}
