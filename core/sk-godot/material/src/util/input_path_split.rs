use crate::model::InputPath;

pub(crate) fn split_input_path(property: &str) -> Option<InputPath> {
    let parts: Vec<&str> = property.split('/').collect();
    if parts.len() < 4 || parts[0] != "nodes" || parts[2] != "inputs" {
        return None;
    }
    Some(InputPath {
        node_id: parts[1].to_owned(),
        input: format!("inputs/{}", parts[3..].join("/")),
    })
}
