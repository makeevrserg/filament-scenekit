pub mod resource {
    pub use sk_environment::SkEnvironment;
    pub use sk_render_settings::SkRenderSettings;
    mod sk_environment;
    mod sk_render_settings;
}

pub(crate) mod util {
    pub(crate) use render_settings_schema::select_render_settings_schema;
    pub(crate) use zero_rotation_build::build_zero_rotation;
    mod render_settings_schema;
    mod zero_rotation_build;
}
