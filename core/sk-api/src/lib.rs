mod frame;
mod session;

pub mod v1 {
    include!(concat!(env!("OUT_DIR"), "/sceneapi.v1.rs"));
}

pub use session::Session;
