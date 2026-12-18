use crate::model::FindingSeverity;
use godot::builtin::{GString, VarDictionary, varray};
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{VarDictionaryExt, VariantExt, format_script_text};

pub(crate) fn format_warning_text(entry: &VarDictionary) -> Result<GString, ScriptValueError> {
    let default_severity = GString::from(&FindingSeverity::Med.to_string());
    let severity = entry
        .resolve_entry("severity", default_severity)
        .to_script_string()?;
    let message = entry
        .resolve_entry("message", GString::new())
        .to_script_string()?;
    let hint = entry
        .resolve_entry("hint", GString::new())
        .to_script_string()?;
    let severity = GString::from(&severity);
    let message = GString::from(&message);
    if hint.is_empty() {
        return format_script_text("[mobile/%s] %s.", &varray![&severity, &message]);
    }
    let values = varray![&severity, &message, &GString::from(&hint)];
    format_script_text("[mobile/%s] %s. %s.", &values)
}

pub(crate) fn format_summary_text(summary: &VarDictionary) -> Result<GString, ScriptValueError> {
    let megabyte = 1024.0 * 1024.0;
    let astc_megabytes = summary
        .resolve_entry("est_astc_bytes", 0)
        .to_script_float()?
        / megabyte;
    let static_thousands = summary.resolve_entry("static_tris", 0).to_script_float()? / 1000.0;
    let cloner_thousands = summary.resolve_entry("cloner_tris", 0).to_script_float()? / 1000.0;
    let gpu_thousands = summary
        .resolve_entry("gpu_instances", 0)
        .to_script_float()?
        / 1000.0;
    let cpu_thousands = summary
        .resolve_entry("cpu_instances", 0)
        .to_script_float()?
        / 1000.0;
    let max_octaves = summary
        .resolve_entry("max_frag_octaves", 0)
        .to_script_int()?;
    let light_count = summary.resolve_entry("light_count", 0).to_script_int()?;
    let values = varray![
        static_thousands,
        cloner_thousands,
        gpu_thousands,
        cpu_thousands,
        max_octaves,
        light_count,
        astc_megabytes,
    ];
    format_script_text(
        "Static: %.1fk tris | Cloners: %.1fk tris (GPU %.1fk / CPU %.1fk) | Max frag noise: %d oct | Lights: %d | ASTC: ~%.1f MB",
        &values,
    )
}
