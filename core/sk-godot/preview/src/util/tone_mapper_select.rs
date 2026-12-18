use godot::classes::environment::ToneMapper;

pub(crate) fn select_tone_mapper(operator: &str) -> ToneMapper {
    match operator {
        "FILMIC" => ToneMapper::FILMIC,
        "LINEAR" => ToneMapper::LINEAR,
        "AGX" => ToneMapper::AGX,
        _ => ToneMapper::ACES,
    }
}
