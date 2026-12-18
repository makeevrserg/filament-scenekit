use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CompileRequest {
    pub manifest: PathBuf,
    pub out_dir: PathBuf,
    pub compiler: Option<MatcCompiler>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MatcCompiler {
    pub path: PathBuf,
    pub flags: Vec<String>,
}
