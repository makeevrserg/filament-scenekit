use crate::cli::model::CompilePreset;

impl CompilePreset {
    pub(crate) fn as_flags(self) -> &'static [&'static str] {
        match self {
            CompilePreset::Desktop => &["-p", "all", "-a", "metal"],
            CompilePreset::DesktopMobile => {
                &["-p", "mobile", "-a", "metal", "-O", "-V", "motionVectors"]
            }
            CompilePreset::Ios => &["-p", "mobile", "-a", "metal"],
            CompilePreset::Android => &["-p", "mobile", "-a", "opengl", "-a", "vulkan", "-S", "-1"],
            CompilePreset::Validate => &[
                "-p",
                "mobile",
                "-a",
                "opengl",
                "-O",
                "--variant-filter",
                "stereo,motionVectors",
            ],
        }
    }
}
