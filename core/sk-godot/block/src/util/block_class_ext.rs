use godot::classes::Object;
use godot::obj::{Gd, Inherits};

const BLOCK_CLASSES: [&str; 7] = [
    "SKMesh",
    "SKCloner",
    "SKEffector",
    "SKField",
    "SKLight",
    "SKLSystem",
    "SKDeformer",
];

pub trait BlockClassExt {
    fn is_sk_block(&self) -> bool;
}

impl<T: Inherits<Object>> BlockClassExt for Gd<T> {
    fn is_sk_block(&self) -> bool {
        let object = self.upcast_ref::<Object>();
        BLOCK_CLASSES.iter().any(|class_name| object.is_class(*class_name))
    }
}
