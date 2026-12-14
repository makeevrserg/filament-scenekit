pub(crate) mod astc {
    pub(crate) mod model {
        pub(crate) use astc_error::AstcError;
        pub(crate) use astc_texture::AstcTexture;
        pub(crate) use basisu::Basisu;
        pub(crate) use psnr_score::PsnrScore;
        mod astc_error;
        mod astc_texture;
        mod basisu;
        mod psnr_score;
    }

    pub(crate) mod util {
        pub(crate) use astc_check::{compute_psnr, verify_astc_layout};
        mod astc_check;
        mod basisu_ext;
    }
}

pub(crate) mod bundle {
    pub(crate) mod model {
        pub(crate) use bundle_options::BundleOptions;
        pub(crate) use bundle_profile::BundleProfile;
        pub(crate) use bundle_report::BundleReport;
        pub(crate) use staged_file::StagedFile;
        pub(crate) use stream_group::StreamGroup;
        mod bundle_options;
        mod bundle_profile;
        mod bundle_report;
        mod staged_file;
        mod stream_group;
    }

    pub(crate) mod util {
        pub(crate) use bundle_write::{format_bundle_report, write_scene_bundle};
        mod bundle_write;
    }
}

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

pub(crate) mod ktx2 {
    pub(crate) mod util {
        pub(crate) use ktx2_encode::encode_rgba8;
        mod ktx2_encode;
    }
}

pub(crate) mod mesh {
    pub(crate) mod model {
        pub(crate) use mesh_error::MeshError;
        pub(crate) use section::Section;
        pub(crate) use slice_reader::SliceReader;
        mod mesh_error;
        mod section;
        mod slice_reader;
    }

    pub(crate) mod util {
        pub(crate) use mesh_bake::bake_mesh;
        mod mesh_bake;
        mod slice_reader_ext;
    }
}

pub(crate) mod pack {
    pub(crate) mod model {
        pub(crate) use color_space::ColorSpace;
        pub(crate) use pack_error::PackError;
        pub(crate) use texture_report::TextureReport;
        mod color_space;
        mod pack_error;
        mod texture_report;
    }

    pub(crate) mod util {
        pub(crate) use pack_bake::{bake_meshes, bake_textures};
        pub(crate) use pack_curl::{bake_curl_paths, enable_all_motion};
        pub(crate) use pack_fs::{
            ASTC_DIR, MANIFEST_FILE, MATERIALS_DIR, MESHES_DIR, PACKED_DIR, STAGING_DIR,
            TEXTURES_DIR, WORK_DIR, create_dir, list_params, read_json, remove_dir, set_json_field,
            write_bytes,
        };
        pub(crate) use pack_params::{collect_used_images, pack_material_params};
        pub(crate) use pack_report::format_texture_report;
        pub(crate) use pack_scene::pack_scene;
        mod pack_bake;
        mod pack_curl;
        mod pack_fs;
        mod pack_params;
        mod pack_report;
        mod pack_scene;
    }
}

pub(crate) mod pixel {
    pub(crate) mod model {
        pub(crate) use pixel_error::PixelError;
        pub(crate) use rgba8::Rgba8;
        mod pixel_error;
        mod rgba8;
    }

    pub(crate) mod util {
        pub(crate) use pixel_codec::{BYTES_PER_PIXEL, decode_image, decode_png, encode_png};
        mod pixel_codec;
        mod rgba8_ext;
    }
}

pub(crate) mod verify {
    pub(crate) mod model {
        pub(crate) use verify_error::VerifyError;
        mod verify_error;
    }

    pub(crate) mod util {
        pub(crate) use scene_verify::verify_same_scene;
        mod scene_verify;
    }
}
