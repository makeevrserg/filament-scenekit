use crate::curl::model::CurlPaths;
use crate::curl::util::{decode_baked_curl_paths, decode_curl_binary};
use crate::graph::util::build_graph;
use crate::manifest::model::{Manifest, ParsedManifest};
use crate::manifest::util::parse_manifest;
use crate::parallel::util::build_worker_pool;
use crate::scene::model::{CurlSlotKey, Index, Prepared, SceneError};
use crate::scene::util::{build_index, build_plan};
use crate::statemachine::util::build_machine;
use crate::timeline::util::{
    build_empty_channels, create_raw_sections, decode_timelines, find_base_value,
};
use std::collections::HashMap;

fn apply_baked_timelines(
    manifest: &mut Manifest,
    timelines_blob: Option<&[u8]>,
) -> Result<(), SceneError> {
    if !manifest.timelines.is_empty() {
        return Ok(());
    }
    let Some(bytes) = timelines_blob.filter(|blob| !blob.is_empty()) else {
        return Ok(());
    };
    manifest.timelines = decode_timelines(bytes)?;
    Ok(())
}

fn build_baked_curls(manifest: &mut Manifest, index: &Index) -> HashMap<CurlSlotKey, CurlPaths> {
    std::mem::take(&mut manifest.baked_curl_paths)
        .iter()
        .filter_map(|baked| {
            let node = *index.nodes.get(&baked.node)?;
            let key = CurlSlotKey {
                node,
                slot: baked.slot,
            };
            Some((key, decode_baked_curl_paths(baked)?))
        })
        .collect()
}

fn insert_curl_blobs(
    baked_curls: &mut HashMap<CurlSlotKey, CurlPaths>,
    index: &Index,
    curl_blobs: &[&[u8]],
) -> Result<(), SceneError> {
    for blob in curl_blobs {
        let decoded = decode_curl_binary(blob)?;
        if let Some(&node) = index.nodes.get(&decoded.node) {
            let key = CurlSlotKey {
                node,
                slot: decoded.slot,
            };
            baked_curls.insert(key, decoded.paths);
        }
    }
    Ok(())
}

impl Prepared {
    pub fn from_json(json: &str) -> Result<Self, SceneError> {
        Self::from_json_with_blobs(json, None, &[])
    }

    pub fn from_json_with_curls(json: &str, curl_blobs: &[&[u8]]) -> Result<Self, SceneError> {
        Self::from_json_with_blobs(json, None, curl_blobs)
    }

    pub fn from_json_with_blobs(
        json: &str,
        timelines_blob: Option<&[u8]>,
        curl_blobs: &[&[u8]],
    ) -> Result<Self, SceneError> {
        let ParsedManifest {
            mut manifest,
            sections,
        } = parse_manifest(json)?;
        apply_baked_timelines(&mut manifest, timelines_blob)?;
        let mut channels = build_empty_channels();
        let mut events = Vec::new();
        let machine = build_machine(&manifest, &mut channels, &mut events);
        let graph = build_graph(manifest.bindings_graph.as_ref(), &mut channels);
        let raw = create_raw_sections(&sections, &channels)?;
        let base_values = channels
            .keys
            .iter()
            .map(|key| find_base_value(&manifest, &raw, &key.target, &key.property))
            .collect();
        let index = build_index(&manifest);
        let mut baked_curls = build_baked_curls(&mut manifest, &index);
        insert_curl_blobs(&mut baked_curls, &index, curl_blobs)?;
        let plan = build_plan(&manifest, &index, &channels);
        let workers = build_worker_pool();
        Ok(Self {
            manifest,
            channels,
            base_values,
            machine,
            graph,
            events,
            index,
            plan,
            workers,
            baked_curls,
        })
    }

    pub fn add_curl_blobs(&mut self, curl_blobs: &[&[u8]]) -> Result<(), SceneError> {
        insert_curl_blobs(&mut self.baked_curls, &self.index, curl_blobs)
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn select_motion_datablocks(&self) -> Vec<String> {
        let mut datablocks: Vec<String> = self
            .plan
            .generators
            .iter()
            .filter_map(|generator| generator.motion.as_ref())
            .flat_map(|program| program.datablocks.iter().cloned())
            .collect();
        datablocks.sort_unstable();
        datablocks.dedup();
        datablocks
    }

    pub fn select_motion_curl_datablocks(&self) -> Vec<String> {
        let mut datablocks: Vec<String> = self
            .plan
            .generators
            .iter()
            .filter_map(|generator| generator.motion.as_ref())
            .filter(|program| program.curl.is_some() || program.attract.is_some())
            .flat_map(|program| program.datablocks.iter().cloned())
            .collect();
        datablocks.sort_unstable();
        datablocks.dedup();
        datablocks
    }

    pub fn select_property_pointers(&self) -> impl Iterator<Item = &str> {
        self.plan
            .properties
            .iter()
            .map(|property| property.pointer.as_str())
    }
}
