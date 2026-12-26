use crate::frame::model::{
    Baseline, FrameLookup, FrameWriter, GeneratorWriteContext, Published, Publisher,
};
use crate::frame::util::{measure_layout, update_deformers, update_properties, update_visibility};
use crate::v1::{Event, Frame};
use sk_core::manifest::model::Manifest;
use sk_core::scene::model::Scene;
use std::collections::HashMap;

fn index_by_id<'a>(ids: impl Iterator<Item = &'a str>) -> HashMap<String, u32> {
    let mut indexes = HashMap::new();
    for (index, id) in ids.enumerate() {
        indexes.entry(id.to_string()).or_insert(index as u32);
    }
    indexes
}

fn build_frame_lookup(manifest: &Manifest) -> FrameLookup {
    let lsystems = manifest
        .generators
        .iter()
        .filter(|generator| generator.kind == "lsystem")
        .map(|generator| generator.id.as_str());
    FrameLookup {
        nodes: index_by_id(manifest.nodes.iter().map(|node| node.uid.as_str())),
        datablocks: index_by_id(manifest.datablocks.iter().map(|block| block.uid.as_str())),
        lsystems: index_by_id(lsystems),
    }
}

fn update_events(events: &mut Vec<Event>, scene: &mut Scene) -> bool {
    events.clear();
    events.extend(
        scene
            .take_events()
            .into_iter()
            .map(|event| Event { name: event.name }),
    );
    !events.is_empty()
}

impl Publisher {
    pub(crate) fn new(manifest: &Manifest) -> Self {
        Self {
            lookup: build_frame_lookup(manifest),
            frame: Frame::default(),
            data: Vec::new(),
            spare: Vec::new(),
            layout: Vec::new(),
            next_layout: Vec::new(),
            modules: Vec::new(),
            lsystems: Vec::new(),
            deformers: Vec::new(),
            is_published: false,
            is_scene_replaced: false,
        }
    }

    fn prepare_buffer(&mut self, scene: &Scene, module_colors: bool) -> bool {
        let total = measure_layout(&mut self.next_layout, scene, module_colors);
        let is_in_place = self.is_published && self.next_layout == self.layout;
        if !is_in_place {
            std::mem::swap(&mut self.data, &mut self.spare);
            self.data.clear();
            self.data.resize(total, 0);
        }
        std::mem::swap(&mut self.layout, &mut self.next_layout);
        is_in_place
    }

    pub(crate) fn mark_scene_replaced(&mut self) {
        self.is_scene_replaced = true;
        for modules in &mut self.modules {
            for track in modules {
                track.table_revision = 0;
                track.basis.clear();
                track.positions_only = false;
            }
        }
        for track in &mut self.lsystems {
            track.revision = 0;
            track.params = None;
            track.epoch = 0;
        }
    }

    pub(crate) fn data(&self) -> &[u8] {
        &self.data
    }

    pub(crate) fn publish(&mut self, scene: &mut Scene, module_colors: bool) -> Published<'_> {
        let is_in_place = self.prepare_buffer(scene, module_colors);
        let Self {
            lookup,
            frame,
            data,
            spare,
            modules,
            lsystems,
            deformers,
            is_published,
            is_scene_replaced,
            ..
        } = self;
        let baseline = match (is_in_place, *is_published) {
            (true, _) => Baseline::InPlace,
            (false, true) => Baseline::Previous(spare),
            (false, false) => Baseline::Nothing,
        };
        frame.revision += 1;
        frame.time = scene.time().as_secs_f64();
        let mut changed = !is_in_place || *is_scene_replaced;
        let mut writer = FrameWriter {
            data: data.as_mut_slice(),
            baseline,
            offset: 0,
            revision: frame.revision,
        };
        changed |= writer.write_nodes(frame, scene);
        let context = GeneratorWriteContext {
            scene,
            lookup,
            module_colors,
            skips_unevaluated: is_in_place && !*is_scene_replaced,
        };
        changed |= writer.write_generators(&mut frame.generators, modules, &context);
        changed |= writer.write_lsystems(&mut frame.lsystems, lsystems, scene, lookup);
        changed |= update_visibility(&mut frame.node_visible, scene.node_visible());
        changed |= update_deformers(
            &mut frame.deformers,
            deformers,
            scene,
            lookup,
            frame.revision,
        );
        changed |= update_properties(&mut frame.properties, scene, *is_scene_replaced);
        changed |= update_events(&mut frame.events, scene);
        *is_published = true;
        *is_scene_replaced = false;
        Published {
            frame,
            data: data.as_slice(),
            changed,
        }
    }
}
