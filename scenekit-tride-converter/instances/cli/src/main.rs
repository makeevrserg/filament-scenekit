use scenekit_tride_converter_cli::model::CliError;
use scenekit_tride_converter_manifest::file::convert_manifest_file;
use std::env;
use std::path::PathBuf;

fn main() -> Result<(), CliError> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let (input, output) = match args.as_slice() {
        [input] => (input, input),
        [input, output] => (input, output),
        _ => return Err(CliError::InvalidArguments),
    };
    convert_manifest_file(input, output)?;
    Ok(())
}
