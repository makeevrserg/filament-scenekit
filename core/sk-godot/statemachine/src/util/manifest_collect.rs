use godot::builtin::{Array, VarArray, Variant};
use godot::classes::Object;
use godot::meta::Element;
use godot::obj::{Gd, Inherits};

pub(crate) fn collect_item_manifests<T: Inherits<Object> + godot::obj::GodotClass>(
    items: &Array<Option<Gd<T>>>,
    arguments: &[Variant],
) -> VarArray
where
    Option<Gd<T>>: Element,
{
    let mut out = VarArray::new();
    for item in items.iter_shared().flatten() {
        let mut object = item.upcast::<Object>();
        out.push(&object.call("manifest", arguments));
    }
    out
}
