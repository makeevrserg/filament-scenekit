use crate::pack::util::{PACKED_DIR, TIMELINES_FILE, enable_all_motion};
use crate::verify::model::VerifyError;
use prost::Message;
use sk_api::session::model::{PreparedSession, Session};
use sk_api::v1::binding_desc::Kind;
use sk_api::v1::command::Action;
use sk_api::v1::datablock_desc::Source;
use sk_api::v1::{Command, Fire, IndexType, PrimitiveDesc, SceneDescription, Slice};
use std::path::Path;
use std::time::Duration;

const TICKS: usize = 240;
const FIRE_AT_TICK: usize = 60;

fn clear_raw_slices(primitive: &mut PrimitiveDesc) {
    primitive.positions = None;
    primitive.normals = None;
    primitive.uvs = None;
    primitive.colors = None;
    primitive.tangents = None;
    primitive.indices = None;
    primitive.index_type = i32::from(IndexType::U32);
}

fn verify_baked_mesh_file(staging: &Path, slice: &Slice) -> Result<(), VerifyError> {
    let prefix = format!("{PACKED_DIR}/");
    let relative = slice
        .uri
        .strip_prefix(&prefix)
        .ok_or(VerifyError::DescriptionMismatch)?;
    let metadata =
        std::fs::metadata(staging.join(relative)).map_err(|_| VerifyError::DescriptionMismatch)?;
    let end = u64::from(slice.offset).saturating_add(u64::from(slice.length));
    if !metadata.is_file() || slice.length == 0 || end > metadata.len() {
        return Err(VerifyError::DescriptionMismatch);
    }
    Ok(())
}

fn normalize_primitives(
    original: &mut SceneDescription,
    repacked: &mut SceneDescription,
    staging: &Path,
) -> Result<(), VerifyError> {
    if original.datablocks.len() != repacked.datablocks.len() {
        return Err(VerifyError::DescriptionMismatch);
    }
    for (left_block, right_block) in original.datablocks.iter_mut().zip(&mut repacked.datablocks) {
        let (Some(Source::Primitives(left)), Some(Source::Primitives(right))) =
            (&mut left_block.source, &mut right_block.source)
        else {
            continue;
        };
        if left.primitives.len() != right.primitives.len() {
            return Err(VerifyError::DescriptionMismatch);
        }
        for (left_prim, right_prim) in left.primitives.iter_mut().zip(&mut right.primitives) {
            if let Some(baked) = right_prim.baked.take() {
                verify_baked_mesh_file(staging, &baked)?;
                clear_raw_slices(left_prim);
                clear_raw_slices(right_prim);
            }
        }
    }
    Ok(())
}

fn verify_descriptions(
    mut original: SceneDescription,
    mut repacked: SceneDescription,
    curl_count: usize,
    staging: &Path,
) -> Result<SceneDescription, VerifyError> {
    if repacked.baked_curl_path_uris.len() != curl_count {
        return Err(VerifyError::DescriptionMismatch);
    }
    repacked
        .baked_texture_uris
        .iter_mut()
        .for_each(String::clear);
    repacked
        .baked_astc_texture_uris
        .iter_mut()
        .for_each(String::clear);
    repacked.baked_curl_path_uris.clear();
    normalize_primitives(&mut original, &mut repacked, staging)?;
    if original.encode_to_vec() != repacked.encode_to_vec() {
        return Err(VerifyError::DescriptionMismatch);
    }
    Ok(original)
}

fn fire_triggers(
    original: &mut Session,
    repacked: &mut Session,
    triggers: &[String],
) -> Result<(), VerifyError> {
    for name in triggers {
        let fire = || Command {
            action: Some(Action::Fire(Fire { id: name.clone() })),
        };
        let first = original
            .apply(fire())
            .err()
            .as_ref()
            .map(ToString::to_string);
        let second = repacked
            .apply(fire())
            .err()
            .as_ref()
            .map(ToString::to_string);
        if first != second {
            return Err(VerifyError::TriggerMismatch { name: name.clone() });
        }
    }
    Ok(())
}

fn load_source_session(source: &str) -> Result<Session, VerifyError> {
    Session::load(source).map_err(|source| VerifyError::SourceManifest { source })
}

fn load_packed_prepared(
    packed: &str,
    timelines_blob: Option<&[u8]>,
    curl_blobs: &[Vec<u8>],
) -> Result<PreparedSession, VerifyError> {
    let slices: Vec<&[u8]> = curl_blobs.iter().map(Vec::as_slice).collect();
    PreparedSession::load_with_timelines(packed, timelines_blob, &slices)
        .map_err(|source| VerifyError::PackedManifest { source })
}

fn verify_baked_timelines_file(
    staging: &Path,
    timelines_blob: Option<&[u8]>,
) -> Result<(), VerifyError> {
    let Some(blob) = timelines_blob else {
        return Ok(());
    };
    let metadata = std::fs::metadata(staging.join(TIMELINES_FILE))
        .map_err(|_| VerifyError::DescriptionMismatch)?;
    if !metadata.is_file() || metadata.len() != blob.len() as u64 {
        return Err(VerifyError::DescriptionMismatch);
    }
    Ok(())
}

fn compare_frames(
    source: &str,
    packed: &str,
    timelines_blob: Option<&[u8]>,
    curl_blobs: &[Vec<u8>],
    triggers: &[String],
    motion: bool,
) -> Result<(), VerifyError> {
    let mut original = load_source_session(source)?;
    let repacked_prepared = load_packed_prepared(packed, timelines_blob, curl_blobs)?;
    let mut repacked = if motion {
        enable_all_motion(&mut original)
            .map_err(|source| VerifyError::SourceManifest { source })?;
        let datablocks: Vec<u32> =
            (0..repacked_prepared.build_description().datablocks.len() as u32).collect();
        repacked_prepared.start(&datablocks)
    } else {
        repacked_prepared.start(&[])
    };
    let tick_step = Duration::from_secs_f64(1.0 / 60.0);
    for tick in 0..TICKS {
        if tick == FIRE_AT_TICK {
            fire_triggers(&mut original, &mut repacked, triggers)?;
        }
        original.tick(tick_step);
        repacked.tick(tick_step);
        let left = original.update_frame(false);
        let left_frame = left.frame.encode_to_vec();
        let left_data = left.data.to_vec();
        let right = repacked.update_frame(false);
        if left_frame != right.frame.encode_to_vec() || left_data != right.data {
            return Err(VerifyError::FrameMismatch { tick, motion });
        }
    }
    Ok(())
}

pub(crate) fn verify_same_scene(
    source: &str,
    packed: &str,
    timelines_blob: Option<&[u8]>,
    curl_blobs: &[Vec<u8>],
    staging: &Path,
) -> Result<(), VerifyError> {
    verify_baked_timelines_file(staging, timelines_blob)?;
    let original = load_source_session(source)?;
    let repacked = load_packed_prepared(packed, timelines_blob, curl_blobs)?;
    let description = verify_descriptions(
        original.build_description(),
        repacked.build_description(),
        curl_blobs.len(),
        staging,
    )?;
    let triggers: Vec<String> = description
        .bindings
        .iter()
        .filter(|binding| matches!(binding.kind, Some(Kind::Trigger(_))))
        .map(|binding| binding.name.clone())
        .collect();
    compare_frames(source, packed, timelines_blob, curl_blobs, &triggers, false)?;
    compare_frames(source, packed, timelines_blob, curl_blobs, &triggers, true)
}
