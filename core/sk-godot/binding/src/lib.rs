pub mod resource {
    pub use sk_binding::SkBinding;
    pub use sk_event::SkEvent;
    mod sk_binding;
    mod sk_event;
}

pub mod util {
    pub use binding_value_seed::seed_binding_values;
    mod binding_value_seed;
}
