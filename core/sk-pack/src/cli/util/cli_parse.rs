use crate::cli::model::{CliArgs, CliError};
use std::path::PathBuf;

const DEFAULT_BASISU: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/filament/bin/basisu"
);

fn take_flag_value(arguments: &mut impl Iterator<Item = String>) -> Result<String, CliError> {
    arguments.next().ok_or(CliError::Usage)
}

pub(crate) fn parse_cli_args(
    mut arguments: impl Iterator<Item = String>,
) -> Result<CliArgs, CliError> {
    let mut basisu = PathBuf::from(DEFAULT_BASISU);
    let mut folders = Vec::new();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--basisu" => basisu = PathBuf::from(take_flag_value(&mut arguments)?),
            _ => folders.push(argument),
        }
    }
    let [folder] = folders.as_slice() else {
        return Err(CliError::Usage);
    };
    Ok(CliArgs {
        folder: PathBuf::from(folder),
        basisu,
    })
}
