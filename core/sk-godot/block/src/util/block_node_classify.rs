use crate::model::BlockNode;
use crate::node::{SkCloner, SkDeformer, SkEffector, SkField, SkLight, SkLSystem, SkMesh};
use godot::classes::Node;
use godot::obj::Gd;

pub fn classify_block_node(node: &Gd<Node>) -> Option<BlockNode> {
    let node = match node.clone().try_cast::<SkMesh>() {
        Ok(mesh) => return Some(BlockNode::Mesh(mesh)),
        Err(node) => node,
    };
    let node = match node.try_cast::<SkCloner>() {
        Ok(cloner) => return Some(BlockNode::Cloner(cloner)),
        Err(node) => node,
    };
    let node = match node.try_cast::<SkLight>() {
        Ok(light) => return Some(BlockNode::Light(light)),
        Err(node) => node,
    };
    let node = match node.try_cast::<SkLSystem>() {
        Ok(lsystem) => return Some(BlockNode::LSystem(lsystem)),
        Err(node) => node,
    };
    let node = match node.try_cast::<SkField>() {
        Ok(field) => return Some(BlockNode::Field(field)),
        Err(node) => node,
    };
    let node = match node.try_cast::<SkDeformer>() {
        Ok(deformer) => return Some(BlockNode::Deformer(deformer)),
        Err(node) => node,
    };
    node.try_cast::<SkEffector>().ok().map(BlockNode::Effector)
}
