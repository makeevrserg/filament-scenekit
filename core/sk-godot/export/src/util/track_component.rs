pub(crate) fn split_component(subs: &mut Vec<String>) -> i64 {
    let is_material_pair = subs.len() == 2 && subs[0] == "material";
    if subs.len() < 2 || is_material_pair {
        return -1;
    }
    let component = match subs.last().map(String::as_str) {
        Some("x" | "r") => 0,
        Some("y" | "g") => 1,
        Some("z" | "b") => 2,
        Some("a") => 3,
        _ => return -1,
    };
    subs.pop();
    component
}

pub(crate) fn append_component(property: &str, component: i64) -> String {
    if component < 0 {
        property.to_owned()
    } else {
        format!("{property}/{component}")
    }
}
