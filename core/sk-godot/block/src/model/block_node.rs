use crate::node::{SkCloner, SkDeformer, SkEffector, SkField, SkLight, SkLSystem, SkMesh};
use godot::obj::Gd;

pub enum BlockNode {
    Mesh(Gd<SkMesh>),
    Cloner(Gd<SkCloner>),
    Light(Gd<SkLight>),
    LSystem(Gd<SkLSystem>),
    Field(Gd<SkField>),
    Deformer(Gd<SkDeformer>),
    Effector(Gd<SkEffector>),
}
