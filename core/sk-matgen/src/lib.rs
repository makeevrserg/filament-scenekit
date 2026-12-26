pub mod cli {
    pub(crate) mod model {
        pub(crate) use cli_args::CliArgs;
        pub(crate) use cli_error::CliError;
        mod cli_args;
        mod cli_error;
    }

    pub mod util {
        pub(crate) use cli_parse::parse_cli_args;
        pub use cli_run::run_cli;
        mod cli_parse;
        mod cli_run;
    }
}

pub(crate) mod emit {
    pub(crate) mod model {
        pub(crate) use scene_variants::SceneVariants;
        pub(crate) use shader_mode::ShaderMode;
        mod scene_variants;
        mod shader_mode;
    }

    pub(crate) mod util {
        pub(crate) use flow_emit::emit_flow_source;
        pub(crate) use material_props::{
            build_shader_name, format_uniform_decl, resolve_blending, resolve_shading_model,
        };
        pub(crate) use motion_glsl::{build_motion_library, build_motion_pass_source};
        pub(crate) use source_emit::emit_material_source;
        pub(crate) use variant_filter::format_variant_filter;
        mod flow_emit;
        mod material_props;
        mod motion_glsl;
        mod source_emit;
        mod variant_filter;
    }
}

pub mod graph {
    pub mod model {
        pub(crate) use compiled::Compiled;
        pub(crate) use gradient_stop::GradientStop;
        pub use graph_error::GraphError;
        pub(crate) use graph_state::GraphState;
        pub(crate) use pending_layer::PendingLayer;
        pub(crate) use read_value::ReadValue;
        pub(crate) use texture_group::TextureGroup;
        pub(crate) use ty::Ty;
        pub(crate) use uniform::Uniform;
        pub(crate) use uniform_spec::UniformSpec;
        pub(crate) use uv_expr::UvExpr;
        mod compiled;
        mod gradient_stop;
        mod graph_error;
        mod graph_state;
        mod pending_layer;
        mod read_value;
        mod texture_group;
        mod ty;
        mod uniform;
        mod uniform_spec;
        mod uv_expr;
    }

    pub(crate) mod util {
        pub(crate) use graph_compile::compile_graph;
        pub(crate) use node_context::{
            apply_transform3, collect_stops, emit_uv, find_input_str, find_link, format_param,
            resolve_image_size, resolve_var,
        };
        pub(crate) use node_emit::emit_node;
        pub(crate) use node_table::select_node_table;
        pub(crate) use noise_emit::emit_noise_node;
        pub(crate) use surface_uniforms::build_surface_uniforms;
        pub(crate) use value_read::{find_f64, find_vec, read_value};
        mod graph_compile;
        mod node_context;
        mod node_emit;
        mod node_table;
        mod noise_emit;
        mod surface_uniforms;
        mod ty_ext;
        mod value_read;
    }
}

pub(crate) mod image {
    pub(crate) mod model {
        pub(crate) use image_size::ImageSize;
        mod image_size;
    }

    pub(crate) mod util {
        pub(crate) use image_size_read::find_image_size;
        mod image_size_read;
    }
}

pub mod material {
    pub mod model {
        pub use compile_error::CompileError;
        pub use compile_preset::CompilePreset;
        pub use compile_report::CompileReport;
        pub use compile_request::{CompileRequest, MatcCompiler};
        pub use kind::Kind;
        pub use material::Material;
        pub use material_error::MaterialError;
        pub(crate) use motion_materials::MotionMaterials;
        pub use options::Options;
        pub use output::Output;
        pub use shader::Shader;
        pub use variant::Variant;
        mod compile_error;
        mod compile_preset;
        mod compile_report;
        mod compile_request;
        mod kind;
        mod material;
        mod material_error;
        mod motion_materials;
        mod options;
        mod output;
        mod shader;
        mod variant;
    }

    pub mod util {
        pub use cached_material_compile::compile_cached_materials;
        pub use material_compile::{compile_materials, format_compile_report};
        pub(crate) use material_compile::{compile_shader, write_generated_materials};
        pub(crate) use material_generate::build_shader_key;
        pub use material_generate::{generate_full, generate_shaders};
        pub(crate) use params_build::build_params_json;
        mod cached_material_compile;
        mod compile_preset_ext;
        mod kind_ext;
        mod material_compile;
        mod material_generate;
        mod params_build;
    }
}

pub(crate) mod usage {
    pub(crate) mod model {
        pub(crate) use usage::Usage;
        mod usage;
    }

    pub(crate) mod util {
        pub(crate) use usage_scan::{scan_usage, select_block_materials};
        mod usage_scan;
    }
}
