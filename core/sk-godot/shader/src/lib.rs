pub(crate) mod model {
    pub(crate) use material_slot_expressions::MaterialSlotExpressions;
    pub(crate) use shader_node_context::ShaderNodeContext;
    mod material_slot_expressions;
    mod shader_node_context;
}

pub mod object {
    pub use sk_mat_shader::SkMatShader;
    mod sk_mat_shader;
}

pub(crate) mod util {
    pub(crate) use emission_build::build_emission;
    pub(crate) use gradient_color_build::build_gradient_color;
    pub(crate) use gradient_stops_sort::sort_gradient_stops;
    pub(crate) use lighting_lines_build::build_lighting_lines;
    pub(crate) use property_value_resolve::resolve_property_value;
    pub(crate) use shader_source_format::{
        format_float_literal, format_identifier, format_vec3_literal, format_vec4_literal,
    };
    mod emission_build;
    mod gradient_color_build;
    mod gradient_stops_sort;
    mod lighting_lines_build;
    mod property_value_resolve;
    mod shader_source_format;
}
