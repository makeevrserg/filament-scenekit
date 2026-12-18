use std::path::Path;

pub(crate) fn format_quarantine_hint(tool: &Path) -> String {
    let tools_dir = tool.parent().unwrap_or(tool);
    format!(
        "{} has the macOS quarantine attribute. If macOS refused to run it, remove the attribute with: xattr -dr com.apple.quarantine \"{}\"",
        tool.display(),
        tools_dir.display()
    )
}

pub(crate) fn format_failed_output(output: String, hint: Option<String>) -> String {
    match hint {
        Some(hint) => format!("{output}\n{hint}"),
        None => output,
    }
}
