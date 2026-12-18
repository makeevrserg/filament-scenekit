use crate::cli::model::{CliArgs, CliError};
use crate::material::model::CompilePreset;
use std::path::PathBuf;

const DEFAULT_MATC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/filament/bin/matc");

fn parse_preset(name: &str) -> Result<CompilePreset, CliError> {
    match name {
        "desktop" => Ok(CompilePreset::Desktop),
        "desktop-mobile" => Ok(CompilePreset::DesktopMobile),
        "ios" => Ok(CompilePreset::Ios),
        "android" => Ok(CompilePreset::Android),
        "validate" => Ok(CompilePreset::Validate),
        _ => Err(CliError::Usage),
    }
}

fn take_flag_value(arguments: &mut impl Iterator<Item = String>) -> Result<String, CliError> {
    arguments.next().ok_or(CliError::Usage)
}

pub(crate) fn parse_cli_args(
    mut arguments: impl Iterator<Item = String>,
) -> Result<CliArgs, CliError> {
    let mut positional = Vec::new();
    let mut matc = PathBuf::from(DEFAULT_MATC);
    let mut preset = None;
    let mut extra = Vec::new();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--compile" => preset = Some(parse_preset(&take_flag_value(&mut arguments)?)?),
            "--matc" => matc = PathBuf::from(take_flag_value(&mut arguments)?),
            "--matc-arg" => extra.push(take_flag_value(&mut arguments)?),
            _ if argument.starts_with("--") => return Err(CliError::Usage),
            _ => positional.push(argument),
        }
    }
    let [manifest, out_dir] = positional.as_slice() else {
        return Err(CliError::Usage);
    };
    Ok(CliArgs {
        manifest: PathBuf::from(manifest),
        out_dir: PathBuf::from(out_dir),
        matc,
        preset,
        extra,
    })
}
