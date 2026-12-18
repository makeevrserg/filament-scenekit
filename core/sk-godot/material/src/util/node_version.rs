pub(crate) fn select_node_version(node_type: &str, version: i64) -> i64 {
    if version > 0 {
        return version;
    }
    match node_type {
        "scenekit_gradient" | "scenekit_noise" => 2,
        _ => 0,
    }
}
