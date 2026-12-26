const PACK_OPTIMIZE_PREFIX: &str = "warning: [optimize] ";
const ASTC_FALLBACK_MARKER: &str = "fell back to ASTC 4x4";

pub(crate) fn extract_pack_optimize_warnings(pack_output: &str, include_all: bool) -> Vec<String> {
    let mut warnings = Vec::new();
    for line in pack_output.lines() {
        let Some(rest) = line.strip_prefix(PACK_OPTIMIZE_PREFIX) else {
            continue;
        };
        if include_all || rest.contains(ASTC_FALLBACK_MARKER) {
            warnings.push(format!("[optimize] {rest}"));
        }
    }
    warnings
}
