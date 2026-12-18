use godot::builtin::VarDictionary;
use sk_godot_manifest::util::ManifestReadExt;
use std::collections::HashSet;

fn hide_subtree(nodes: &[VarDictionary], index: usize, hidden: &mut HashSet<usize>) {
    if !hidden.insert(index) {
        return;
    }
    let Some(node) = nodes.get(index) else {
        return;
    };
    for child in node.read_list("children").iter_shared() {
        let child_index = child.try_to_relaxed::<i64>().unwrap_or(-1);
        if let Ok(child_index) = usize::try_from(child_index) {
            hide_subtree(nodes, child_index, hidden);
        }
    }
}

pub(crate) fn collect_hidden_indices(
    manifest: &VarDictionary,
    nodes: &[VarDictionary],
) -> HashSet<usize> {
    let mut hidden = HashSet::new();
    let source_uids = manifest
        .read_sections("generators")
        .iter()
        .flat_map(|generator| generator.read_section("cloner").read_list("sources").iter_shared().collect::<Vec<_>>())
        .map(|uid| uid.stringify().to_string())
        .collect::<Vec<_>>();
    for uid in source_uids {
        let matching = nodes.iter().enumerate().filter(|(_, node)| node.read_text("uid") == uid);
        for (index, _) in matching {
            hide_subtree(nodes, index, &mut hidden);
        }
    }
    hidden
}
