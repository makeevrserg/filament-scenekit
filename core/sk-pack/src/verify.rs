use prost::Message;
use sk_api::Session;
use sk_api::v1::command::Action;
use sk_api::v1::{Command, Fire, SceneDescription, binding_desc};

const DT_SECONDS: f32 = 1.0 / 60.0;
const TICKS: usize = 240;
const FIRE_AT_TICK: usize = 60;

pub(crate) fn check_same_scene(source: &str, packed: &str) -> Result<(), String> {
    let mut original = Session::load(source).map_err(|error| format!("source manifest: {error}"))?;
    let mut repacked = Session::load(packed).map_err(|error| format!("packed manifest: {error}"))?;
    let description = original.build_description();
    if description.encode_to_vec() != strip_baked(repacked.build_description()).encode_to_vec() {
        return Err("packed manifest describes a different scene".to_string());
    }
    let triggers: Vec<String> = description
        .bindings
        .iter()
        .filter(|binding| matches!(binding.kind, Some(binding_desc::Kind::Trigger(_))))
        .map(|binding| binding.name.clone())
        .collect();
    for tick in 0..TICKS {
        if tick == FIRE_AT_TICK {
            for name in &triggers {
                let fire = || Command { action: Some(Action::Fire(Fire { id: name.clone() })) };
                let first = original.apply(fire());
                let second = repacked.apply(fire());
                if first != second {
                    return Err(format!("trigger {name} answers differently"));
                }
            }
        }
        original.tick(DT_SECONDS);
        repacked.tick(DT_SECONDS);
        let left = original.update_frame(false);
        let left = (left.frame.encode_to_vec(), left.data.to_vec());
        let right = repacked.update_frame(false);
        if left.0 != right.frame.encode_to_vec() || left.1 != right.data {
            return Err(format!("frame {tick} differs between the source and the packed manifest"));
        }
    }
    Ok(())
}

fn strip_baked(mut description: SceneDescription) -> SceneDescription {
    description.baked_texture_uris.iter_mut().for_each(String::clear);
    description.baked_astc_texture_uris.iter_mut().for_each(String::clear);
    for block in &mut description.datablocks {
        if let Some(sk_api::v1::datablock_desc::Source::Primitives(primitives)) = &mut block.source {
            primitives.primitives.iter_mut().for_each(|primitive| primitive.baked = None);
        }
    }
    description
}
