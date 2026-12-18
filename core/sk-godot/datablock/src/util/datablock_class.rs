use godot::builtin::Variant;
use godot::classes::Object;
use godot::obj::Gd;

const DATABLOCK_CLASSES: [&str; 3] = ["SKSphere", "SKPlane", "SKImportedMesh"];

pub fn is_datablock(value: &Variant) -> bool {
    value
        .try_to::<Gd<Object>>()
        .is_ok_and(|object| DATABLOCK_CLASSES.iter().any(|class| object.is_class(*class)))
}
