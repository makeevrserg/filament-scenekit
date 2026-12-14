use crate::astc::model::Basisu;
use crate::bundle::util::{format_bundle_report, write_scene_bundle};
use crate::cli::model::CliError;
use crate::cli::util::parse_cli_args;
use crate::pack::util::pack_scene;
use std::process::ExitCode;

#[expect(clippy::print_stdout, reason = "CLI console output")]
fn write_output_line(line: &str) {
    println!("{line}");
}

fn execute_cli() -> Result<String, CliError> {
    let args = parse_cli_args(std::env::args().skip(1))?;
    let mut lines = Vec::new();
    if !args.bundle_only {
        let basisu = Basisu::new(args.basisu);
        let summary = pack_scene(&args.folder, &basisu).map_err(|source| CliError::Pack {
            folder: args.folder.clone(),
            source,
        })?;
        lines.push(summary);
    }
    if let Some(options) = &args.bundle {
        let folder = &args.folder;
        let report = write_scene_bundle(folder, options).map_err(|source| CliError::Pack {
            folder: folder.clone(),
            source,
        })?;
        lines.push(format_bundle_report(&report));
    }
    Ok(lines.join("\n"))
}

pub fn run_cli() -> ExitCode {
    match execute_cli() {
        Ok(summary) => {
            write_output_line(&summary);
            ExitCode::SUCCESS
        }
        Err(error) => {
            write_output_line(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
