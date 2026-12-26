use crate::model::{ExportJobRequest, ExportStepOutcome, ToolResolution, ToolStep};
use crate::util::{format_failed_output, format_quarantine_hint};
use sk_core::process::api::ToolRunner;
use sk_matgen::material::model::{CompileError, CompilePreset, CompileRequest, MatcCompiler};
use sk_matgen::material::util::{compile_materials, format_compile_report};
use sk_pack::astc::model::Basisu;
use sk_pack::bundle::model::{BundleOptions, BundleProfile};
use sk_pack::bundle::util::{format_bundle_report, write_scene_bundle};
use sk_pack::pack::model::PackError;
use sk_pack::pack::util::pack_scene;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;

pub(crate) struct RunToolStepUseCase<'a> {
    runner: &'a dyn ToolRunner,
}

impl<'a> RunToolStepUseCase<'a> {
    pub(crate) fn new(runner: &'a dyn ToolRunner) -> Self {
        Self { runner }
    }

    fn find_quarantine_hint(&self, tool: &Path) -> Option<String> {
        if !cfg!(target_os = "macos") {
            return None;
        }
        let mut command = Command::new("/usr/bin/xattr");
        command.arg("-p").arg("com.apple.quarantine").arg(tool);
        let checked = self.runner.run_tool(&mut command, &AtomicBool::new(false));
        if !checked.is_ok_and(|output| output.is_success) {
            return None;
        }
        Some(format_quarantine_hint(tool))
    }

    fn run_matgen_step(
        &self,
        request: &ExportJobRequest,
        out_name: &str,
        preset: CompilePreset,
        extra_flags: &[&str],
        cancel: &AtomicBool,
    ) -> ExportStepOutcome {
        let matc = match &request.matc {
            ToolResolution::Found { path } => path,
            ToolResolution::Missing { message } => {
                return ExportStepOutcome::Finished {
                    code: Self::MISSING_TOOL_CODE,
                    output: message.clone(),
                };
            }
        };
        let flags = preset
            .as_flags()
            .iter()
            .chain(extra_flags)
            .map(|flag| (*flag).to_owned())
            .collect();
        let compile_request = CompileRequest {
            manifest: request.dir.join("manifest.json"),
            out_dir: request.dir.join(out_name),
            compiler: Some(MatcCompiler {
                path: matc.clone(),
                flags,
            }),
        };
        match compile_materials(&compile_request, self.runner, cancel) {
            Ok(report) if report.failed == 0 => ExportStepOutcome::Finished {
                code: 0,
                output: format_compile_report(&report),
            },
            Ok(report) => ExportStepOutcome::Finished {
                code: 1,
                output: format_failed_output(
                    format_compile_report(&report),
                    self.find_quarantine_hint(matc),
                ),
            },
            Err(CompileError::Cancelled) => ExportStepOutcome::Cancelled,
            Err(error) => ExportStepOutcome::Finished {
                code: 1,
                output: error.to_string(),
            },
        }
    }

    fn build_pack_failure(
        &self,
        request: &ExportJobRequest,
        error: &PackError,
        basisu: &Path,
    ) -> ExportStepOutcome {
        let output = format!("sk-pack {}: {error}", request.dir.display());
        ExportStepOutcome::Finished {
            code: 1,
            output: format_failed_output(output, self.find_quarantine_hint(basisu)),
        }
    }

    fn run_pack_step(&self, request: &ExportJobRequest, cancel: &AtomicBool) -> ExportStepOutcome {
        let basisu_path = match &request.basisu {
            ToolResolution::Found { path } => path,
            ToolResolution::Missing { message } => {
                return ExportStepOutcome::Finished {
                    code: Self::MISSING_TOOL_CODE,
                    output: message.clone(),
                };
            }
        };
        let basisu = Basisu::new(basisu_path.clone());
        let summary = match pack_scene(&request.dir, &basisu, self.runner, cancel) {
            Ok(summary) => summary,
            Err(PackError::Cancelled) => return ExportStepOutcome::Cancelled,
            Err(error) => return self.build_pack_failure(request, &error, basisu_path),
        };
        let Some(bundle_path) = &request.bundle_path else {
            return ExportStepOutcome::Finished {
                code: 0,
                output: summary,
            };
        };
        let options = BundleOptions {
            output: bundle_path.clone(),
            profile: BundleProfile::Universal,
            mobile_materials: Some(request.dir.join("materials-mobile")),
            desktop_materials: Some(request.dir.join("materials")),
            compression_level: BundleOptions::DEFAULT_COMPRESSION_LEVEL,
        };
        match write_scene_bundle(&request.dir, &options, cancel) {
            Ok(report) => ExportStepOutcome::Finished {
                code: 0,
                output: format!("{summary}\n{}", format_bundle_report(&report)),
            },
            Err(PackError::Cancelled) => ExportStepOutcome::Cancelled,
            Err(error) => self.build_pack_failure(request, &error, basisu_path),
        }
    }

    pub(crate) fn invoke(
        &self,
        step: ToolStep,
        request: &ExportJobRequest,
        cancel: &AtomicBool,
    ) -> ExportStepOutcome {
        match step {
            ToolStep::DesktopShaders => self.run_matgen_step(
                request,
                "materials",
                CompilePreset::Desktop,
                &Self::DESKTOP_EXTRA_FLAGS,
                cancel,
            ),
            ToolStep::MobileShaders => {
                self.run_matgen_step(request, "materials-mobile", CompilePreset::Android, &[], cancel)
            }
            ToolStep::Pack => self.run_pack_step(request, cancel),
        }
    }

    const DESKTOP_EXTRA_FLAGS: [&'static str; 4] = ["-a", "opengl", "-a", "vulkan"];
    const MISSING_TOOL_CODE: i64 = -1;
}
