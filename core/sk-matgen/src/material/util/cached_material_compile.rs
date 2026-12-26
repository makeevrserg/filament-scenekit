use crate::material::model::{CompileError, CompileReport, CompileRequest, MatcCompiler, Shader};
use crate::material::util::{
    build_shader_key, compile_materials, compile_shader, write_generated_materials,
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use rayon::{ThreadBuilder, ThreadPoolBuilder};
use sk_core::process::api::ToolRunner;
use std::fs;
use std::io::{self, ErrorKind};
use std::num::NonZero;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::thread;
use std::time::UNIX_EPOCH;
use tempfile::NamedTempFile;

const FREE_CORES: usize = 2;

fn build_cache_error(path: &Path, error: io::Error) -> CompileError {
    CompileError::Cache {
        path: path.to_path_buf(),
        source: Box::new(error),
    }
}

fn build_compiler_key(compiler: &MatcCompiler) -> Result<String, CompileError> {
    let build_error = |error: io::Error| CompileError::ReadCompiler {
        path: compiler.path.clone(),
        source: Box::new(error),
    };
    let metadata = fs::metadata(&compiler.path).map_err(build_error)?;
    let modified = metadata.modified().map_err(build_error)?;
    let age = modified.duration_since(UNIX_EPOCH).unwrap_or_default();
    Ok(format!(
        "{}\n{}\n{}\n{}",
        compiler.path.display(),
        metadata.len(),
        age.as_nanos(),
        compiler.flags.join(" ")
    ))
}

fn save_compiled(compiled: &Path, cached: &Path) -> Result<(), CompileError> {
    let folder = cached.parent().unwrap_or(Path::new(""));
    let copy = NamedTempFile::new_in(folder).map_err(|error| build_cache_error(cached, error))?;
    fs::copy(compiled, copy.path()).map_err(|error| build_cache_error(cached, error))?;
    copy.persist(cached)
        .map_err(|error| build_cache_error(cached, error.error))?;
    Ok(())
}

fn load_compiled(cached: &Path, compiled: &Path) -> Result<bool, CompileError> {
    match fs::copy(cached, compiled) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(build_cache_error(cached, error)),
    }
}

pub fn compile_cached_materials(
    request: &CompileRequest,
    cache_dir: &Path,
    runner: &dyn ToolRunner,
    cancel: &AtomicBool,
) -> Result<CompileReport, CompileError> {
    let Some(compiler) = &request.compiler else {
        return compile_materials(request, runner, cancel);
    };
    let compiler_key = build_compiler_key(compiler)?;
    let output = write_generated_materials(request)?;
    fs::create_dir_all(cache_dir).map_err(|error| build_cache_error(cache_dir, error))?;
    let compile = |shader: &Shader| -> Result<Option<String>, CompileError> {
        let key = build_shader_key(&format!("{compiler_key}\n{}", shader.source));
        let cached = cache_dir.join(format!("{key}.filamat"));
        let mat = request.out_dir.join(format!("{}.mat", shader.file));
        let compiled = mat.with_extension("filamat");
        if load_compiled(&cached, &compiled)? {
            return Ok(None);
        }
        fs::write(&mat, &shader.source).map_err(|error| CompileError::WriteOutput {
            source: Box::new(error),
        })?;
        if let Some(message) = compile_shader(runner, compiler, &mat, cancel)? {
            return Ok(Some(format!("FAIL {}\n{message}", shader.file)));
        }
        save_compiled(&compiled, &cached)?;
        Ok(None)
    };
    let cores = thread::available_parallelism().map_or(1, NonZero::get);
    let compile_all = || {
        output
            .shaders
            .par_iter()
            .map(compile)
            .collect::<Result<Vec<_>, _>>()
    };
    let compiled = ThreadPoolBuilder::new()
        .num_threads(cores.saturating_sub(FREE_CORES).max(1))
        .build_scoped(ThreadBuilder::run, |pool| pool.install(compile_all))
        .map_err(|error| CompileError::StartThreads {
            source: Box::new(error),
        })??;
    let lines: Vec<String> = compiled.into_iter().flatten().collect();
    Ok(CompileReport {
        failed: lines.len(),
        lines,
        warnings: output.warnings,
    })
}
