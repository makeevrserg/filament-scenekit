pub(crate) mod description {
    pub(crate) mod model {
        pub(crate) use description_lookup::DescriptionLookup;
        mod description_lookup;
    }

    pub(crate) mod util {
        pub(crate) use datablock_describe::describe_datablock;
        pub(crate) use description_build::build_description;
        pub(crate) use view_describe::{describe_environment, describe_view};
        mod datablock_describe;
        mod description_build;
        mod view_describe;
    }
}

pub mod frame {
    pub mod model {
        pub(crate) use baseline::Baseline;
        pub(crate) use deformer_track::DeformerTrack;
        pub(crate) use frame_lookup::FrameLookup;
        pub(crate) use frame_writer::FrameWriter;
        pub(crate) use generator_write_context::GeneratorWriteContext;
        pub(crate) use lsystem_track::{LSystemTrack, PulseParams};
        pub(crate) use module_regions::ModuleRegions;
        pub(crate) use module_track::ModuleTrack;
        pub use published::Published;
        pub(crate) use publisher::Publisher;
        mod baseline;
        mod deformer_track;
        mod frame_lookup;
        mod frame_writer;
        mod generator_write_context;
        mod lsystem_track;
        mod module_regions;
        mod module_track;
        mod published;
        mod publisher;
    }

    pub mod util {
        pub(crate) use frame_encode::{
            COLOR_ROW_BYTES, NODE_ROW_BYTES, measure_layout, scale_columns, select_motion_uniforms,
            store_floats, store_rows, update_module_basis,
        };
        pub(crate) use frame_state::{update_deformers, update_properties, update_visibility};
        pub(crate) use span_ext::build_span;
        pub use span_ext::select_span_slice;
        mod frame_encode;
        mod frame_state;
        mod frame_writer_ext;
        mod publisher_ext;
        mod span_ext;
    }
}

pub mod session {
    pub mod model {
        pub use prepared_session::PreparedSession;
        pub use session::Session;
        pub use session_error::SessionError;
        mod prepared_session;
        mod session;
        mod session_error;
    }

    pub(crate) mod util {
        mod prepared_session_ext;
        mod session_ext;
    }
}

pub mod v1 {
    include!(concat!(env!("OUT_DIR"), "/sceneapi.v1.rs"));
}

#[cfg(test)]
#[path = "../test"]
mod test {
    mod frame {
        mod util {
            mod frame_encode_test;
        }
    }

    mod session {
        mod util {
            mod session_ext_test;
        }
    }
}
