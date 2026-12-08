use std::path::PathBuf;

const PROTO_ROOT: &str = "../proto";
const SCENE_API: &str = "sceneapi/v1/scene_api.proto";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed={PROTO_ROOT}");
    let scene_api = format!("{PROTO_ROOT}/{SCENE_API}");
    let descriptors = protox::Compiler::new([PROTO_ROOT])?
        .include_imports(true)
        .include_source_info(true)
        .open_files([&scene_api])?
        .encode_file_descriptor_set();
    let descriptor_path = PathBuf::from(std::env::var("OUT_DIR")?).join("scene_api.fds");
    std::fs::write(&descriptor_path, descriptors)?;
    prost_build::Config::new()
        .file_descriptor_set_path(&descriptor_path)
        .skip_protoc_run()
        .compile_protos(&[&scene_api], &[PROTO_ROOT])?;
    Ok(())
}
