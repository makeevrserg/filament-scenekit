use crate::pack::util::enable_all_motion;
use crate::verify::model::VerifyError;
use prost::Message;
use sk_api::session::model::Session;
use sk_api::v1::binding_desc::Kind;
use sk_api::v1::command::Action;
use sk_api::v1::datablock_desc::Source;
use sk_api::v1::{Command, Fire, SceneDescription};
use std::time::Duration;

const TICKS: usize = 240;
const FIRE_AT_TICK: usize = 60;

fn strip_baked(mut description: SceneDescription) -> SceneDescription {
    description
        .baked_texture_uris
        .iter_mut()
        .for_each(String::clear);
    description
        .baked_astc_texture_uris
        .iter_mut()
        .for_each(String::clear);
    for block in &mut description.datablocks {
        if let Some(Source::Primitives(primitives)) = &mut block.source {
            primitives
                .primitives
                .iter_mut()
                .for_each(|primitive| primitive.baked = None);
        }
    }
    description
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

fn load_packed_session(packed: &str) -> Result<Session, VerifyError> {
    Session::load(packed).map_err(|source| VerifyError::PackedManifest { source })
}

fn compare_frames(
    source: &str,
    packed: &str,
    triggers: &[String],
    motion: bool,
) -> Result<(), VerifyError> {
    let mut original = load_source_session(source)?;
    let mut repacked = load_packed_session(packed)?;
    if motion {
        enable_all_motion(&mut original)
            .map_err(|source| VerifyError::SourceManifest { source })?;
        enable_all_motion(&mut repacked)
            .map_err(|source| VerifyError::PackedManifest { source })?;
    }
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

pub(crate) fn verify_same_scene(source: &str, packed: &str) -> Result<(), VerifyError> {
    let original = load_source_session(source)?;
    let repacked = load_packed_session(packed)?;
    let description = original.build_description();
    let repacked_description = strip_baked(repacked.build_description());
    if description.encode_to_vec() != repacked_description.encode_to_vec() {
        return Err(VerifyError::DescriptionMismatch);
    }
    let triggers: Vec<String> = description
        .bindings
        .iter()
        .filter(|binding| matches!(binding.kind, Some(Kind::Trigger(_))))
        .map(|binding| binding.name.clone())
        .collect();
    compare_frames(source, packed, &triggers, false)?;
    compare_frames(source, packed, &triggers, true)
}
