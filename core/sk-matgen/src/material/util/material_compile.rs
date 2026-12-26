use crate::material::model::{
    CompileError, CompileReport, CompileRequest, MatcCompiler, Material, Options, Output, Shader,
};
use crate::material::util::generate_full;
use sk_core::process::api::ToolRunner;
use sk_core::process::model::ToolRunError;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

fn is_generated_artifact(path: &Path) -> bool {
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
    let is_shader = matches!(
        path.extension().and_then(OsStr::to_str),
        Some("mat" | "filamat")
    );
    name.ends_with(".params.json") || is_shader
}

fn remove_stale_outputs(dir: &Path) -> Result<(), CompileError> {
    let entries = fs::read_dir(dir).map_err(|error| CompileError::CleanDir {
        path: dir.to_path_buf(),
        source: Box::new(error),
    })?;
    for entry in entries {
        let path = entry
            .map_err(|error| CompileError::CleanDir {
                path: dir.to_path_buf(),
                source: Box::new(error),
            })?
            .path();
        if is_generated_artifact(&path) {
            fs::remove_file(&path).map_err(|error| CompileError::CleanDir {
                path: dir.to_path_buf(),
                source: Box::new(error),
            })?;
        }
    }
    Ok(())
}

fn write_material_params(out_dir: &Path, materials: &[Material]) -> Result<(), CompileError> {
    for material in materials {
        let params = serde_json::to_string_pretty(&material.params).unwrap_or_default();
        let target = out_dir.join(format!("{}.params.json", material.id));
        fs::write(target, params).map_err(|error| CompileError::WriteOutput {
            source: Box::new(error),
        })?;
    }
    Ok(())
}

pub(crate) fn compile_shader(
    runner: &dyn ToolRunner,
    compiler: &MatcCompiler,
    mat: &Path,
    cancel: &AtomicBool,
) -> Result<Option<String>, CompileError> {
    let out = mat.with_extension("filamat");
    let mut command = Command::new(&compiler.path);
    command.args(&compiler.flags).arg("-o").arg(&out).arg(mat);
    match runner.run_tool(&mut command, cancel) {
        Ok(output) if output.is_success => Ok(None),
        Ok(output) => Ok(Some(format!("{}{}", output.stdout, output.stderr))),
        Err(ToolRunError::Cancelled) => Err(CompileError::Cancelled),
        Err(error) => Ok(Some(error.to_string())),
    }
}

fn write_shaders(
    request: &CompileRequest,
    runner: &dyn ToolRunner,
    shaders: &[Shader],
    warnings: Vec<String>,
    cancel: &AtomicBool,
) -> Result<CompileReport, CompileError> {
    let mut lines = Vec::new();
    let mut failed = 0;
    for shader in shaders {
        if cancel.load(Ordering::Relaxed) {
            return Err(CompileError::Cancelled);
        }
        let path = request.out_dir.join(format!("{}.mat", shader.file));
        fs::write(&path, &shader.source).map_err(|error| CompileError::WriteOutput {
            source: Box::new(error),
        })?;
        let Some(compiler) = &request.compiler else {
            lines.push(format!("wrote {}", shader.file));
            continue;
        };
        match compile_shader(runner, compiler, &path, cancel)? {
            None => lines.push(format!("ok   {}", shader.file)),
            Some(message) => {
                failed += 1;
                lines.push(format!("FAIL {}\n{message}", shader.file));
            }
        }
    }
    Ok(CompileReport {
        lines,
        warnings,
        failed,
    })
}

pub(crate) fn write_generated_materials(request: &CompileRequest) -> Result<Output, CompileError> {
    let manifest_text = fs::read_to_string(&request.manifest);
    let text = manifest_text.map_err(|error| CompileError::ReadManifest {
        path: request.manifest.clone(),
        source: Box::new(error),
    })?;
    let options = Options {
        asset_root: request.manifest.parent().map(Path::to_path_buf),
    };
    let output = generate_full(&text, &options)?;
    fs::create_dir_all(&request.out_dir).map_err(|error| CompileError::CreateDir {
        path: request.out_dir.clone(),
        source: Box::new(error),
    })?;
    remove_stale_outputs(&request.out_dir)?;
    write_material_params(&request.out_dir, &output.materials)?;
    Ok(output)
}

pub fn compile_materials(
    request: &CompileRequest,
    runner: &dyn ToolRunner,
    cancel: &AtomicBool,
) -> Result<CompileReport, CompileError> {
    let output = write_generated_materials(request)?;
    write_shaders(request, runner, &output.shaders, output.warnings, cancel)
}

pub fn format_compile_report(report: &CompileReport) -> String {
    let warnings = report
        .warnings
        .iter()
        .map(|warning| format!("warning: {warning}"));
    let lines: Vec<String> = report.lines.iter().cloned().chain(warnings).collect();
    lines.join("\n")
}
