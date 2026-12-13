pub(crate) mod godot {
    mod scene_kit_extension;
    mod sk_core;
}

pub(crate) mod model {
    pub(crate) use frame_snapshot::FrameSnapshot;
    pub(crate) use module_snapshot::ModuleSnapshot;
    mod frame_snapshot;
    mod module_snapshot;
}

pub(crate) mod util {
    pub(crate) use buffer_convert::{
        build_mesh_dictionary, decode_le_floats, pack_multimesh_transforms,
    };
    pub(crate) use variant_convert::{
        build_bindings_dictionary, build_generators_array, build_layer_states_dictionary,
        build_properties_dictionary, build_value_variant, find_variant_action, insert_entry,
        resolve_duration,
    };
    mod buffer_convert;
    mod variant_convert;
}
