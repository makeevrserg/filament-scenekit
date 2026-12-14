use crate::curve::util::evaluate_curve;
use crate::lsystem::model::{CrossFrame, Drawing, Geometry, Group, Pen, Recipe, Sample, Scratch};
use crate::lsystem::util::{apply_pen_v, sample_path, trim_samples};
use crate::manifest::model::Curve;
use crate::math::model::Vec3;
use crate::math::util::{
    add, build_quat_from_to, cross, mul, normalize, pack_orthonormal_frame,
    pack_orthonormal_frame_signed, resolve_ortho_tangent, sub,
};
use std::f32::consts::TAU;
use std::ops::Add as _;

const EMPTY_BOUNDS: [f32; 6] = [
    f32::MAX,
    f32::MAX,
    f32::MAX,
    f32::MIN,
    f32::MIN,
    f32::MIN,
];

pub(crate) fn build_empty_geometry() -> Geometry {
    Geometry {
        lines: false,
        positions: Vec::new(),
        normals: Vec::new(),
        tangents: Vec::new(),
        uvs: Vec::new(),
        flow: Vec::new(),
        indices: Vec::new(),
        groups: Vec::new(),
        bounds: EMPTY_BOUNDS,
    }
}

pub(crate) fn build_empty_scratch() -> Scratch {
    Scratch {
        samples: Vec::new(),
        axes: Vec::new(),
        frames: Vec::new(),
        face_normals: Vec::new(),
    }
}

fn clear_geometry(geometry: &mut Geometry) {
    geometry.positions.clear();
    geometry.normals.clear();
    geometry.tangents.clear();
    geometry.uvs.clear();
    geometry.flow.clear();
    geometry.indices.clear();
    geometry.groups.clear();
    geometry.bounds = EMPTY_BOUNDS;
}

fn push_vertex(
    geometry: &mut Geometry,
    position: Vec3,
    normal: Vec3,
    packed_tangent: [i16; 4],
    uv: [f32; 2],
    sample: &Sample,
) -> u32 {
    let index = (geometry.positions.len() / 3) as u32;
    geometry.positions.extend(position);
    geometry.normals.extend(normal);
    geometry.tangents.extend(packed_tangent);
    geometry.uvs.extend(uv);
    geometry
        .flow
        .extend([sample.distance, sample.route[0], sample.route[1], 0.0]);
    for (axis, &coord) in position.iter().enumerate() {
        geometry.bounds[axis] = geometry.bounds[axis].min(coord);
        geometry.bounds[axis + 3] = geometry.bounds[axis + 3].max(coord);
    }
    index
}

fn emit_lines(samples: &[Sample], out: &mut Geometry) {
    let base = (out.positions.len() / 3) as u32;
    for sample in samples {
        out.positions.extend(sample.position);
        out.flow
            .extend([sample.distance, sample.route[0], sample.route[1], 0.0]);
    }
    for index in 0..samples.len() as u32 - 1 {
        out.indices.extend([base + index, base + index + 1]);
    }
}

fn compute_transport_frames(
    samples: &[Sample],
    axes: &mut Vec<Vec3>,
    frames: &mut Vec<CrossFrame>,
) {
    axes.clear();
    frames.clear();
    let count = samples.len();
    for index in 0..count {
        let delta = if index + 1 < count {
            sub(samples[index + 1].position, samples[index].position)
        } else {
            sub(samples[index].position, samples[index - 1].position)
        };
        axes.push(normalize(delta).unwrap_or([0.0; 3]));
    }
    let first = axes[0];
    let mut up = if first[1].abs() > 0.9 {
        normalize(cross([1.0, 0.0, 0.0], first)).unwrap_or([0.0; 3])
    } else {
        normalize(cross([0.0, 1.0, 0.0], first)).unwrap_or([0.0; 3])
    };
    frames.push(CrossFrame {
        left: cross(up, first),
        up,
    });
    for index in 1..count {
        let prev = axes[index - 1];
        let curr = axes[index];
        if prev != [0.0; 3] && curr != [0.0; 3] {
            up = build_quat_from_to(prev, curr).rotate(up);
        }
        frames.push(CrossFrame {
            left: cross(up, curr),
            up,
        });
    }
}

fn compute_turtle_frames(samples: &[Sample], axes: &mut Vec<Vec3>, frames: &mut Vec<CrossFrame>) {
    axes.clear();
    frames.clear();
    let count = samples.len();
    let mut previous = [0.0, 1.0, 0.0];
    for index in 0..count {
        let delta = if index + 1 < count {
            sub(samples[index + 1].position, samples[index].position)
        } else {
            sub(samples[index].position, samples[index - 1].position)
        };
        let axis = normalize(delta).unwrap_or(previous);
        previous = axis;
        axes.push(axis);
        let left = normalize(cross(samples[index].up, axis)).unwrap_or([0.0; 3]);
        let up = normalize(cross(axis, left)).unwrap_or(samples[index].up);
        frames.push(CrossFrame { left, up });
    }
}

fn evaluate_taper(curve: Option<&Curve>, param: f32) -> f32 {
    curve
        .filter(|defined| !defined.points.is_empty())
        .map_or(1.0, |defined| evaluate_curve(defined, param))
}

fn emit_tube_caps(
    scratch: &Scratch,
    radii: &[f32],
    radial: u32,
    sines: &[f32],
    cosines: &[f32],
    out: &mut Geometry,
) {
    let samples = &scratch.samples;
    let last = samples.len() - 1;
    for (index, is_end) in [(0_usize, false), (last, true)] {
        let frame = scratch.frames[index];
        let axis = scratch.axes[index];
        let normal = if is_end { axis } else { mul(axis, -1.0) };
        let packed_tangent = pack_orthonormal_frame(frame.up, normal);
        let center = push_vertex(
            out,
            samples[index].position,
            normal,
            packed_tangent,
            [0.5, 0.5],
            &samples[index],
        );
        for seg in 0..radial as usize {
            let dir = add(mul(frame.up, -cosines[seg]), mul(frame.left, sines[seg]));
            let uv = [0.5 + 0.5 * cosines[seg], 0.5 + 0.5 * sines[seg]];
            push_vertex(
                out,
                add(samples[index].position, mul(dir, radii[index])),
                normal,
                packed_tangent,
                uv,
                &samples[index],
            );
        }
        for seg in 0..radial {
            let a = center + 1 + seg;
            let b = center + 1 + (seg + 1) % radial;
            if is_end {
                out.indices.extend([center, a, b]);
            } else {
                out.indices.extend([center, b, a]);
            }
        }
    }
}

fn emit_tube(recipe: &Recipe, reach: f32, scratch: &mut Scratch, out: &mut Geometry) {
    compute_transport_frames(&scratch.samples, &mut scratch.axes, &mut scratch.frames);
    let radial = recipe.render.radial.max(3);
    let scale = recipe.values.scale as f32 * 0.5;
    let base = (out.positions.len() / 3) as u32;
    let taper_curve = recipe.render.taper.as_ref();
    let mut sines = Vec::with_capacity(radial as usize);
    let mut cosines = Vec::with_capacity(radial as usize);
    for seg in 0..radial {
        let angle = seg as f32 / radial as f32 * TAU;
        let (sin, cos) = angle.sin_cos();
        sines.push(sin);
        cosines.push(cos);
    }
    let mut radii = Vec::with_capacity(scratch.samples.len());
    for (index, sample) in scratch.samples.iter().enumerate() {
        let frame = scratch.frames[index];
        let param = if reach > 0.0 {
            sample.distance / reach
        } else {
            0.0
        };
        let radius = sample.width * scale * evaluate_taper(taper_curve, param);
        radii.push(radius);
        for seg in 0..radial as usize {
            let dir = add(mul(frame.up, -cosines[seg]), mul(frame.left, sines[seg]));
            let tangent = add(mul(frame.up, sines[seg]), mul(frame.left, cosines[seg]));
            push_vertex(
                out,
                add(sample.position, mul(dir, radius)),
                dir,
                pack_orthonormal_frame(tangent, dir),
                [seg as f32 / radial as f32, sample.v],
                sample,
            );
        }
    }
    for row in 0..scratch.samples.len() as u32 - 1 {
        for seg in 0..radial {
            let a = base + row * radial + seg;
            let a1 = base + row * radial + (seg + 1) % radial;
            let b = a + radial;
            let b1 = a1 + radial;
            out.indices.extend([a, b1, b, a, a1, b1]);
        }
    }
    if recipe.render.cap_ends {
        emit_tube_caps(scratch, &radii, radial, &sines, &cosines, out);
    }
}

fn fill_ribbon_grid(recipe: &Recipe, pen: &Pen, columns: usize, scratch: &mut Scratch) {
    let fold = (pen.section.fold as f32).to_radians();
    let (fold_sin, fold_cos) = fold.sin_cos();
    let ruffle = &pen.section.ruffle;
    scratch.face_normals.clear();
    for (index, sample) in scratch.samples.iter().enumerate() {
        let frame = scratch.frames[index];
        let half = 0.5
            * pen.width as f32
            * recipe.values.scale as f32
            * sample.width
            * evaluate_taper(pen.taper.as_ref(), sample.v);
        let cycle = TAU * ruffle.waves as f32 * sample.v;
        let phase_cycle = cycle + (ruffle.phase as f32).to_radians();
        let waves = [phase_cycle.sin(), cycle.sin()];
        for col in 0..columns {
            let u = col as f32 / (columns - 1) as f32;
            let signed = (1.0 - 2.0 * u) * half;
            let wave = if signed > 0.0 { waves[0] } else { waves[1] };
            let lift = if half > 0.0 {
                let ratio = signed / half;
                ruffle.amplitude as f32 * half * ratio.powi(2) * wave
            } else {
                0.0
            };
            let along = signed * fold_cos - lift * fold_sin * signed.signum();
            let normal = signed.abs() * fold_sin + lift * fold_cos;
            scratch.face_normals.push(add(
                sample.position,
                add(mul(frame.left, along), mul(frame.up, normal)),
            ));
        }
    }
}

fn emit_ribbon(recipe: &Recipe, pen: &Pen, scratch: &mut Scratch, out: &mut Geometry) {
    compute_turtle_frames(&scratch.samples, &mut scratch.axes, &mut scratch.frames);
    let columns = pen.section.columns.clamp(3, 15) as usize;
    let base = (out.positions.len() / 3) as u32;
    let rows = scratch.samples.len();
    let stride = 2 * columns;
    fill_ribbon_grid(recipe, pen, columns, scratch);
    let grid = &scratch.face_normals;
    let mut row_normals = Vec::with_capacity(columns);
    let mut row_tangents = Vec::with_capacity(columns);
    for row in 0..rows {
        let v = scratch.samples[row].v;
        let fallback = scratch.frames[row].up;
        row_normals.clear();
        row_tangents.clear();
        for col in 0..columns {
            let left_pos = grid[row * columns + col.saturating_sub(1)];
            let right_pos = grid[row * columns + col.add(1).min(columns - 1)];
            let prev_pos = grid[row.saturating_sub(1) * columns + col];
            let next_pos = grid[row.add(1).min(rows - 1) * columns + col];
            let du = sub(right_pos, left_pos);
            let normal = normalize(cross(du, sub(next_pos, prev_pos))).unwrap_or(fallback);
            row_normals.push(normal);
            row_tangents.push(resolve_ortho_tangent(du, normal));
        }
        for side in 0..2 {
            let sign = if side == 0 { 1.0 } else { -1.0 };
            for col in 0..columns {
                let normal = row_normals[col];
                let oriented = if side == 0 { normal } else { mul(normal, -1.0) };
                push_vertex(
                    out,
                    grid[row * columns + col],
                    oriented,
                    pack_orthonormal_frame_signed(row_tangents[col], oriented, sign),
                    [col as f32 / (columns - 1) as f32, v],
                    &scratch.samples[row],
                );
            }
        }
    }
    for row in 0..rows - 1 {
        let row_start = base + (row * stride) as u32;
        let next_start = row_start + stride as u32;
        for col in 0..columns as u32 - 1 {
            let a = row_start + col;
            let b = next_start + col;
            out.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
        for col in 0..columns as u32 - 1 {
            let a = row_start + columns as u32 + col;
            let b = next_start + columns as u32 + col;
            out.indices.extend([a, b + 1, a + 1, a, b, b + 1]);
        }
    }
}

fn emit_trunk_paths(recipe: &Recipe, drawing: &Drawing, scratch: &mut Scratch, out: &mut Geometry) {
    let trunk_start = out.indices.len() as u32;
    let reach = drawing
        .paths
        .iter()
        .filter(|path| path.pen.is_none())
        .filter_map(|path| path.points.last())
        .map(|point| point.distance)
        .fold(0.0_f32, f32::max);
    for path in drawing
        .paths
        .iter()
        .filter(|path| path.pen.is_none() && path.points.len() >= 2)
    {
        sample_path(&recipe.curve, drawing, path, 0.0, &mut scratch.samples);
        trim_samples(recipe, &mut scratch.samples);
        if scratch.samples.len() < 2 {
            continue;
        }
        if out.lines {
            emit_lines(&scratch.samples, out);
        } else {
            emit_tube(recipe, reach, scratch, out);
        }
    }
    out.groups.push(Group {
        material: recipe.render.material.clone(),
        start: trunk_start,
        count: out.indices.len() as u32 - trunk_start,
    });
}

fn emit_pen_paths(
    recipe: &Recipe,
    pen: &Pen,
    pen_char: char,
    drawing: &Drawing,
    scratch: &mut Scratch,
    out: &mut Geometry,
) {
    let start = out.indices.len() as u32;
    let ruffle = &pen.section.ruffle;
    let density = if ruffle.amplitude != 0.0 && ruffle.waves > 0.0 {
        8.0 * ruffle.waves as f32
    } else {
        0.0
    };
    for path in drawing
        .paths
        .iter()
        .filter(|path| path.pen == Some(pen_char) && path.points.len() >= 2)
    {
        sample_path(&recipe.curve, drawing, path, density, &mut scratch.samples);
        apply_pen_v(path, &mut scratch.samples);
        if out.lines {
            emit_lines(&scratch.samples, out);
        } else {
            emit_ribbon(recipe, pen, scratch, out);
        }
    }
    out.groups.push(Group {
        material: pen.material.clone(),
        start,
        count: out.indices.len() as u32 - start,
    });
}

pub(crate) fn build_mesh(
    recipe: &Recipe,
    drawing: &Drawing,
    scratch: &mut Scratch,
    out: &mut Geometry,
) {
    clear_geometry(out);
    let mode = recipe.render.mode.as_str();
    out.lines = mode == "lines";
    if mode == "none" {
        return;
    }
    emit_trunk_paths(recipe, drawing, scratch, out);
    for (symbol, pen) in &recipe.pens {
        let Some(pen_char) = symbol.chars().next() else {
            continue;
        };
        emit_pen_paths(recipe, pen, pen_char, drawing, scratch, out);
    }
}
