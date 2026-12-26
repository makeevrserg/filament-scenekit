use crate::bundle::model::{BundleOptions, BundleProfile};
use crate::cli::model::{CliArgs, CliError};
use std::path::PathBuf;

const DEFAULT_BASISU: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/filament/bin/basisu"
);
const MIN_COMPRESSION_LEVEL: i32 = 1;
const MAX_COMPRESSION_LEVEL: i32 = 22;

fn take_flag_value(arguments: &mut impl Iterator<Item = String>) -> Result<String, CliError> {
    arguments.next().ok_or(CliError::Usage)
}

fn parse_profile(value: &str) -> Result<BundleProfile, CliError> {
    match value {
        "android" | "mobile" => Ok(BundleProfile::Android),
        "ios" => Ok(BundleProfile::Ios),
        "desktop" => Ok(BundleProfile::Desktop),
        "universal" => Ok(BundleProfile::Universal),
        _ => Err(CliError::InvalidProfile {
            value: value.to_string(),
        }),
    }
}

fn parse_level(value: &str) -> Result<i32, CliError> {
    let parsed = value.parse::<i32>().map_err(|_| CliError::InvalidLevel {
        value: value.to_string(),
    })?;
    if !(MIN_COMPRESSION_LEVEL..=MAX_COMPRESSION_LEVEL).contains(&parsed) {
        return Err(CliError::InvalidLevel {
            value: value.to_string(),
        });
    }
    Ok(parsed)
}

pub(crate) fn parse_cli_args(
    mut arguments: impl Iterator<Item = String>,
) -> Result<CliArgs, CliError> {
    let mut basisu = PathBuf::from(DEFAULT_BASISU);
    let mut bundle_output = None;
    let mut bundle_only = false;
    let mut profile = BundleProfile::Android;
    let mut mobile_materials = None;
    let mut desktop_materials = None;
    let mut compression_level = BundleOptions::DEFAULT_COMPRESSION_LEVEL;
    let mut folders = Vec::new();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--basisu" => basisu = PathBuf::from(take_flag_value(&mut arguments)?),
            "--bundle" => bundle_output = Some(PathBuf::from(take_flag_value(&mut arguments)?)),
            "--bundle-only" => bundle_only = true,
            "--profile" => profile = parse_profile(&take_flag_value(&mut arguments)?)?,
            "--mobile-materials" => {
                mobile_materials = Some(PathBuf::from(take_flag_value(&mut arguments)?));
            }
            "--desktop-materials" => {
                desktop_materials = Some(PathBuf::from(take_flag_value(&mut arguments)?));
            }
            "--level" => compression_level = parse_level(&take_flag_value(&mut arguments)?)?,
            _ => folders.push(argument),
        }
    }
    let [folder] = folders.as_slice() else {
        return Err(CliError::Usage);
    };
    if bundle_only && bundle_output.is_none() {
        return Err(CliError::MissingBundleOutput);
    }
    let bundle = bundle_output.map(|output| BundleOptions {
        output,
        profile,
        mobile_materials,
        desktop_materials,
        compression_level,
    });
    Ok(CliArgs {
        folder: PathBuf::from(folder),
        basisu,
        bundle,
        bundle_only,
    })
}
