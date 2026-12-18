use godot::builtin::{VarArray, VarDictionary, Variant, varray, vdict};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt, format_script_text};

pub(crate) fn add_combo_track(
    combos: &mut VarDictionary,
    mapped: &VarDictionary,
    track: i32,
) -> Result<(), ScriptValueError> {
    let combo_key = format_script_text(
        "%s|%s",
        &varray![
            &mapped.read_entry("target")?,
            &mapped.read_entry("property")?
        ],
    )?;
    if !combos.contains_key(&combo_key) {
        let combo = vdict! { "mapped" => mapped, "tracks" => &VarDictionary::new() };
        combos.set(&combo_key, &combo);
    }
    let combo = combos
        .read_entry(&combo_key.to_string())?
        .to_script_dictionary()?;
    let mut tracks = combo.read_entry("tracks")?.to_script_dictionary()?;
    tracks.set(&mapped.read_entry("component")?, i64::from(track));
    Ok(())
}

pub(crate) fn group_channel(
    grouped: &mut VarDictionary,
    order: &mut VarArray,
    target: &Variant,
    channel: &VarDictionary,
) -> Result<(), ScriptValueError> {
    if !grouped.contains_key(target) {
        grouped.set(target, &VarArray::new());
        order.push(target);
    }
    let mut channels = grouped.get(target).unwrap_or_default().to_script_array()?;
    channels.push(channel);
    Ok(())
}
