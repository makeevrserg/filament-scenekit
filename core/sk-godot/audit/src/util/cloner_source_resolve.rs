use crate::model::ClonerSources;
use godot::builtin::NodePath;
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_block::util::BlockClassExt;
use sk_godot_scriptvalue::model::ScriptValueError;
use sk_godot_scriptvalue::util::{GdExt, VariantExt};

fn is_child_source(child: &Gd<Node>) -> bool {
    if child.is_sk_class("SKMesh") {
        return true;
    }
    child.is_class("Node3D") && !child.is_sk_block() && !child.is_class("Camera3D")
}

fn collect_source_roots(cloner: &Gd<Node>) -> Result<Vec<Gd<Node>>, ScriptValueError> {
    let sources = cloner.read_property("sources").to_script_array()?;
    if sources.is_empty() {
        let children = cloner.get_children();
        return Ok(children.iter_shared().filter(is_child_source).collect());
    }
    let mut roots = Vec::new();
    for source in sources.iter_shared() {
        if source.to_script_string()?.is_empty() {
            continue;
        }
        let path = source
            .try_to::<NodePath>()
            .map_err(|_| ScriptValueError::Convert {
                expected: "NodePath",
                found: source.get_type(),
            })?;
        if let Some(node) = cloner.get_node_or_null(&path) {
            roots.push(node);
        }
    }
    Ok(roots)
}

fn collect_root_meshes(root: Gd<Node>, meshes: &mut Vec<Gd<Node>>) {
    let mut stack = vec![root];
    while let Some(current) = stack.pop() {
        if current.is_sk_class("SKMesh") {
            meshes.push(current);
        } else {
            stack.extend(current.get_children().iter_shared());
        }
    }
}

pub(crate) fn resolve_cloner_sources(cloner: &Gd<Node>) -> Result<ClonerSources, ScriptValueError> {
    let roots = collect_source_roots(cloner)?;
    let slot_count = roots.len() as i64;
    let mut meshes = Vec::new();
    for root in roots {
        collect_root_meshes(root, &mut meshes);
    }
    Ok(ClonerSources { slot_count, meshes })
}
