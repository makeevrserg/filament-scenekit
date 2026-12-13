use std::path::PathBuf;

const PROTO_ROOT: &str = "../proto";
const PROTO_FILES: [&str; 2] = [
    "sceneapi/v1/scene_api.proto",
    "sceneapi/v1/scene_description.proto",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed={PROTO_ROOT}");
    let files = PROTO_FILES.map(|file| format!("{PROTO_ROOT}/{file}"));
    let descriptors = protox::Compiler::new([PROTO_ROOT])?
        .include_imports(true)
        .include_source_info(true)
        .open_files(&files)?
        .encode_file_descriptor_set();
    let descriptor_path = PathBuf::from(std::env::var("OUT_DIR")?).join("scene_api.fds");
    std::fs::write(&descriptor_path, descriptors)?;
    prost_build::Config::new()
        .file_descriptor_set_path(&descriptor_path)
        .skip_protoc_run()
        .compile_protos(&files, &[PROTO_ROOT])?;
    Ok(())
}
