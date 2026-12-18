pub(crate) mod model {
    pub(crate) use input_path::InputPath;
    mod input_path;
}

pub mod resource {
    pub use sk_mat_node::SkMatNode;
    pub use sk_material::SkMaterial;
    mod sk_mat_node;
    mod sk_material;
}

pub(crate) mod util {
    pub(crate) use editable_kind::is_editable_kind;
    pub(crate) use gradient_stops::build_stop_list;
    pub(crate) use input_path_split::split_input_path;
    pub(crate) use mat_node_schema::{select_mat_node_all, select_mat_node_schema};
    pub(crate) use node_version::select_node_version;
    mod editable_kind;
    mod gradient_stops;
    mod input_path_split;
    mod mat_node_schema;
    mod node_version;
}
