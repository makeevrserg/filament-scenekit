use godot::builtin::VarDictionary;
use sk_godot_manifest::util::ManifestReadExt;

pub(crate) fn format_count(count: i64) -> String {
    if count >= 1000 {
        return format!("{:.1}k", count as f64 / 1000.0);
    }
    count.to_string()
}

pub(crate) fn count_severity(findings: &[VarDictionary], severity: &str) -> usize {
    findings
        .iter()
        .filter(|entry| {
            let value = entry.read_text("severity");
            let value = if value.is_empty() { "LOW" } else { value.as_str() };
            value == severity
        })
        .count()
}
