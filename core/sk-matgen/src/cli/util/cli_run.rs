use crate::cli::model::{CliArgs, CliError};
use crate::cli::util::parse_cli_args;
use crate::material::model::{CompilePreset, CompileReport, CompileRequest, MatcCompiler};
use crate::material::util::{compile_materials, format_compile_report};
use sk_core::process::api::ToolRunner;
use sk_core::process::system::SystemToolRunner;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

fn build_matc_flags(args: &CliArgs) -> Vec<String> {
    args.preset
        .map(CompilePreset::as_flags)
        .unwrap_or_default()
        .iter()
        .copied()
        .map(String::from)
        .chain(args.extra.iter().cloned())
        .collect()
}

fn build_compile_request(args: &CliArgs) -> CompileRequest {
    let compiler = args.preset.map(|_| MatcCompiler {
        path: args.matc.clone(),
        flags: build_matc_flags(args),
    });
    CompileRequest {
        manifest: args.manifest.clone(),
        out_dir: args.out_dir.clone(),
        compiler,
    }
}

fn execute_cli(args: &CliArgs, runner: &dyn ToolRunner) -> Result<CompileReport, CliError> {
    let request = build_compile_request(args);
    let cancel = AtomicBool::new(false);
    let report = compile_materials(&request, runner, &cancel)?;
    Ok(report)
}

#[expect(clippy::print_stdout, reason = "CLI console output")]
fn write_output_line(line: &str) {
    println!("{line}");
}

pub fn run_cli() -> ExitCode {
    let args = match parse_cli_args(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(error) => {
            write_output_line(&error.to_string());
            return ExitCode::from(2);
        }
    };
    let runner = SystemToolRunner;
    let report = match execute_cli(&args, &runner) {
        Ok(report) => report,
        Err(error) => {
            write_output_line(&error.to_string());
            return ExitCode::FAILURE;
        }
    };
    let text = format_compile_report(&report);
    if !text.is_empty() {
        write_output_line(&text);
    }
    if report.failed > 0 {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
