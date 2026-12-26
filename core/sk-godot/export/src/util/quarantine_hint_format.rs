use std::path::Path;

pub(crate) fn format_quarantine_hint(tool: &Path) -> String {
    let tools_dir = tool.parent().unwrap_or(tool);
    let is_bundled = tools_dir.ends_with("addons/scenekit/bin/macos/tools");
    let addon_dir = tools_dir.parent().filter(|_| is_bundled);
    let quarantined_dir = addon_dir.unwrap_or(tools_dir);
    format!(
        "{} has the macOS quarantine attribute. If macOS refused to run it, remove the attribute with: xattr -dr com.apple.quarantine \"{}\"",
        tool.display(),
        quarantined_dir.display()
    )
}

pub(crate) fn format_failed_output(output: String, hint: Option<String>) -> String {
    match hint {
        Some(hint) => format!("{output}\n{hint}"),
        None => output,
    }
}
