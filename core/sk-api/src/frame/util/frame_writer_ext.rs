use crate::frame::model::{
    Baseline, FrameLookup, FrameWriter, GeneratorWriteContext, LSystemTrack, ModuleRegions,
    ModuleTrack, PulseParams,
};
use crate::frame::util::{
    COLOR_ROW_BYTES, NODE_ROW_BYTES, build_span, scale_columns, select_motion_uniforms,
    store_floats, store_rows, update_module_basis,
};
use crate::v1::{Frame, GeneratorFrame, LSystemFrame, ModuleFrame, MotionFrame, Pulses};
use sk_core::lsystem::model::LSystem;
use sk_core::motion::model::ModuleMotion;
use sk_core::scene::model::{GeneratorOutput, ModuleOutput, Scene};
use std::ops::Range;

fn is_region_changed(
    baseline: Baseline<'_>,
    overwritten: bool,
    previous: &Range<usize>,
    written: &[u8],
) -> bool {
    match baseline {
        Baseline::InPlace => overwritten,
        Baseline::Previous(old) => old.get(previous.clone()) != Some(written),
        Baseline::Nothing => true,
    }
}

fn build_empty_module_track() -> ModuleTrack {
    ModuleTrack {
        transforms: 0..0,
        colors: 0..0,
        datablock: None,
        generator_revision: 0,
        scale: None,
        revision: 0,
        table: 0..0,
        uniforms: 0..0,
        table_revision: 0,
        published_table_revision: 0,
        basis: Vec::new(),
        positions_only: false,
    }
}

fn build_empty_lsystem_track() -> LSystemTrack {
    LSystemTrack {
        rows: 0..0,
        params: None,
        epoch: 0,
        revision: 0,
    }
}

fn fill_module_frame(
    module_frame: &mut ModuleFrame,
    track: &ModuleTrack,
    count: usize,
    module_colors: bool,
    motion_width: Option<u32>,
) {
    module_frame.count = count as u32;
    module_frame.transforms = Some(build_span(track.transforms.clone()));
    module_frame.colors = module_colors.then(|| build_span(track.colors.clone()));
    module_frame.datablock = track.datablock;
    module_frame.revision = track.revision;
    module_frame.positions_only = track.positions_only;
    module_frame.motion = motion_width.map(|width| MotionFrame {
        table: Some(build_span(track.table.clone())),
        width,
        table_revision: track.published_table_revision,
        uniforms: Some(build_span(track.uniforms.clone())),
    });
}

impl FrameWriter<'_> {
    fn claim(&mut self, bytes: usize) -> Range<usize> {
        let range = self.offset..self.offset + bytes;
        self.offset = range.end;
        range
    }

    fn claim_module_regions(
        &mut self,
        module: &ModuleOutput,
        module_colors: bool,
    ) -> ModuleRegions {
        let motion = module.motion.as_ref();
        let transforms = self.claim(module.transforms.len() * NODE_ROW_BYTES);
        let color_bytes = if module_colors {
            module.transforms.len() * COLOR_ROW_BYTES
        } else {
            0
        };
        let colors = self.claim(color_bytes);
        let table_bytes = motion.map_or(0, |motion| motion.table.len() * size_of::<f32>());
        let table = self.claim(table_bytes);
        let uniform_bytes = motion.map_or(0, |motion| motion.uniforms.len() * COLOR_ROW_BYTES);
        let uniforms = self.claim(uniform_bytes);
        ModuleRegions {
            transforms,
            colors,
            table,
            uniforms,
        }
    }

    fn write_rows<const N: usize>(
        &mut self,
        range: &Range<usize>,
        previous: &Range<usize>,
        rows: impl Iterator<Item = [f32; N]>,
    ) -> bool {
        let overwritten = store_rows(&mut self.data[range.clone()], rows);
        is_region_changed(
            self.baseline,
            overwritten,
            previous,
            &self.data[range.clone()],
        )
    }

    fn write_floats(
        &mut self,
        range: &Range<usize>,
        previous: &Range<usize>,
        values: &[f32],
    ) -> bool {
        let overwritten = store_floats(&mut self.data[range.clone()], values);
        is_region_changed(
            self.baseline,
            overwritten,
            previous,
            &self.data[range.clone()],
        )
    }

    fn write_module_geometry(
        &mut self,
        module: &ModuleOutput,
        track: &ModuleTrack,
        scale: Option<[f32; 3]>,
        regions: &ModuleRegions,
        module_colors: bool,
    ) -> bool {
        let transforms_changed = match scale {
            Some(_) => self.write_rows(
                &regions.transforms,
                &track.transforms,
                module
                    .transforms
                    .iter()
                    .map(|transform| scale_columns(*transform, scale)),
            ),
            None => self.write_floats(
                &regions.transforms,
                &track.transforms,
                module.transforms.as_flattened(),
            ),
        };
        let colors_changed = module_colors
            && self.write_rows(&regions.colors, &track.colors, module.select_colors());
        transforms_changed || colors_changed
    }

    fn write_module_motion(
        &mut self,
        motion: &ModuleMotion,
        track: &mut ModuleTrack,
        scale: Option<[f32; 3]>,
        regions: &ModuleRegions,
        skips_unevaluated: bool,
    ) -> bool {
        let is_table_kept = skips_unevaluated && track.table_revision == motion.table_revision;
        let table_changed = if is_table_kept {
            false
        } else {
            self.write_floats(&regions.table, &track.table, &motion.table)
        };
        if table_changed || track.published_table_revision == 0 {
            track.published_table_revision = self.revision;
        }
        let uniforms_changed = self.write_rows(
            &regions.uniforms,
            &track.uniforms,
            select_motion_uniforms(motion, scale),
        );
        table_changed || uniforms_changed
    }

    fn resolve_positions_only(
        &self,
        track: &mut ModuleTrack,
        transforms: &Range<usize>,
        has_motion: bool,
        datablock_changed: bool,
        changed: bool,
    ) -> bool {
        if has_motion {
            track.basis.clear();
            return false;
        }
        if !changed {
            return track.positions_only;
        }
        if datablock_changed {
            track.basis.clear();
        }
        update_module_basis(&mut track.basis, &self.data[transforms.clone()])
    }

    fn write_module(
        &mut self,
        module_frame: &mut ModuleFrame,
        module: &ModuleOutput,
        track: &mut ModuleTrack,
        generator_revision: u64,
        context: &GeneratorWriteContext<'_>,
    ) -> bool {
        let scale = context.scene.find_module_scale(module);
        let datablock = context.lookup.datablocks.get(&module.datablock).copied();
        let motion = module.motion.as_ref();
        let count = motion.map_or(module.transforms.len(), |motion| motion.rows);
        let regions = self.claim_module_regions(module, context.module_colors);
        let is_unevaluated = context.skips_unevaluated
            && track.generator_revision == generator_revision
            && track.scale == scale;
        let datablock_changed = datablock != track.datablock;
        let mut differs = datablock_changed;
        if !is_unevaluated {
            differs |=
                self.write_module_geometry(module, track, scale, &regions, context.module_colors);
            if let Some(motion) = motion {
                differs |= self.write_module_motion(
                    motion,
                    track,
                    scale,
                    &regions,
                    context.skips_unevaluated,
                );
            }
        }
        let changed = differs || track.revision == 0;
        if changed {
            track.revision = self.revision;
        }
        let positions_only = self.resolve_positions_only(
            track,
            &regions.transforms,
            motion.is_some(),
            datablock_changed,
            changed,
        );
        track.transforms = regions.transforms;
        track.colors = regions.colors;
        track.datablock = datablock;
        track.generator_revision = generator_revision;
        track.scale = scale;
        track.table = regions.table;
        track.uniforms = regions.uniforms;
        if let Some(motion) = motion {
            track.table_revision = motion.table_revision;
        } else {
            track.table_revision = 0;
            track.published_table_revision = 0;
        }
        track.positions_only = positions_only;
        fill_module_frame(
            module_frame,
            track,
            count,
            context.module_colors,
            motion.map(|motion| motion.width),
        );
        changed
    }

    fn write_lsystem(
        &mut self,
        frame: &mut LSystemFrame,
        output: &GeneratorOutput,
        track: &mut LSystemTrack,
        scene: &Scene,
        lookup: &FrameLookup,
    ) -> bool {
        let system = scene.find_lsystem(&output.id);
        frame.lsystem = lookup.lsystems.get(&output.id).copied();
        frame.node = lookup.nodes.get(&output.node).copied();
        frame.epoch = system.map_or(0, LSystem::epoch);
        let epoch_changed = frame.epoch != track.epoch;
        track.epoch = frame.epoch;
        let table = system.and_then(LSystem::pulses);
        let row_bytes = table.map_or(0, |pulses| pulses.rows.len() * size_of::<f32>());
        let rows = self.claim(row_bytes);
        let params = table.map(|pulses| PulseParams {
            count: pulses.count,
            capacity: pulses.capacity,
            length: pulses.length,
            tail: pulses.tail,
            spread: pulses.spread,
        });
        let mut differs = params != track.params;
        if let Some(pulses) = table {
            differs |= self.write_floats(&rows, &track.rows, &pulses.rows);
        }
        let pulses_changed = differs || track.revision == 0;
        if pulses_changed {
            track.revision = self.revision;
        }
        frame.pulses = table.map(|pulses| Pulses {
            rows: Some(build_span(rows.clone())),
            count: pulses.count,
            capacity: pulses.capacity,
            length: pulses.length,
            tail: pulses.tail,
            spread: pulses.spread,
        });
        frame.pulses_revision = track.revision;
        track.rows = rows;
        track.params = params;
        epoch_changed || pulses_changed
    }

    pub(crate) fn write_nodes(&mut self, frame: &mut Frame, scene: &Scene) -> bool {
        frame.changed_nodes.clear();
        let worlds = scene.node_worlds();
        let region = self.claim(worlds.len() * NODE_ROW_BYTES);
        for (node, world) in worlds.iter().enumerate() {
            let start = region.start + node * NODE_ROW_BYTES;
            let row = start..start + NODE_ROW_BYTES;
            let scaled = scale_columns(world.0, scene.find_node_scale(node));
            if self.write_rows(&row, &row, std::iter::once(scaled)) {
                frame.changed_nodes.push(node as u32);
            }
        }
        frame.node_worlds = Some(build_span(region));
        !frame.changed_nodes.is_empty()
    }

    pub(crate) fn write_generators(
        &mut self,
        frames: &mut Vec<GeneratorFrame>,
        tracks: &mut Vec<Vec<ModuleTrack>>,
        context: &GeneratorWriteContext<'_>,
    ) -> bool {
        let generators = context.scene.generators();
        frames.resize_with(generators.len(), GeneratorFrame::default);
        tracks.resize_with(generators.len(), Vec::new);
        frames
            .iter_mut()
            .zip(generators)
            .zip(tracks.iter_mut())
            .fold(false, |changed, ((frame, generator), modules)| {
                frame.node = context.lookup.nodes.get(&generator.node).copied();
                frame
                    .modules
                    .resize_with(generator.modules.len(), ModuleFrame::default);
                modules.resize_with(generator.modules.len(), build_empty_module_track);
                let revision = generator.revision;
                let modules_changed = frame
                    .modules
                    .iter_mut()
                    .zip(&generator.modules)
                    .zip(modules.iter_mut())
                    .fold(false, |module_changed, ((module_frame, module), track)| {
                        module_changed
                            | self.write_module(module_frame, module, track, revision, context)
                    });
                changed | modules_changed
            })
    }

    pub(crate) fn write_lsystems(
        &mut self,
        frames: &mut Vec<LSystemFrame>,
        tracks: &mut Vec<LSystemTrack>,
        scene: &Scene,
        lookup: &FrameLookup,
    ) -> bool {
        let outputs = scene.select_lsystem_outputs();
        frames.resize_with(outputs.len(), LSystemFrame::default);
        tracks.resize_with(outputs.len(), build_empty_lsystem_track);
        frames.iter_mut().zip(outputs).zip(tracks.iter_mut()).fold(
            false,
            |changed, ((frame, output), track)| {
                changed | self.write_lsystem(frame, output, track, scene, lookup)
            },
        )
    }
}
