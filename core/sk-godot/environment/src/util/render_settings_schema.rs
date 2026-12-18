use godot::builtin::Color;
use sk_godot_schema::model::ParamSchema;

const QUALITY: [&str; 4] = ["LOW", "MEDIUM", "HIGH", "ULTRA"];

fn build_post_effect_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_bool("bloom/enabled", false)
        .with_float("bloom/strength", 0.5)
        .with_int("bloom/resolution", 384, "16,2048,1")
        .with_int("bloom/levels", 6, "1,12,1")
        .with_bool("bloom/threshold", true)
        .with_float("bloom/highlight", 1000.0)
        .with_options("bloom/quality", &QUALITY, "MEDIUM")
        .with_bool("bloom/lensFlare", false)
        .with_bool("fog/enabled", false)
        .with_float("fog/distance", 0.0)
        .with_float("fog/maximumOpacity", 1.0)
        .with_float("fog/height", 0.0)
        .with_float("fog/heightFalloff", 1.0)
        .with_float("fog/density", 0.1)
        .with_bool("fog/fogColorFromIbl", false)
        .with_color("fog/color", Color::WHITE)
        .with_bool("vignette/enabled", false)
        .with_float("vignette/midPoint", 0.5)
        .with_float("vignette/roundness", 0.5)
        .with_float("vignette/feather", 0.5)
        .with_color("vignette/color", Color::BLACK)
}

fn build_tone_and_ssao_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_options(
            "toneMapping/operator",
            &[
                "ACES",
                "ACES_LEGACY",
                "FILMIC",
                "LINEAR",
                "PBR_NEUTRAL",
                "AGX",
                "GENERIC",
            ],
            "ACES",
        )
        .with_float("toneMapping/exposure", 0.0)
        .with_bool("toneMapping/luminanceScaling", false)
        .with_bool("toneMapping/gamutMapping", false)
        .with_float("toneMapping/saturation", 1.0)
        .with_bool("ssao/enabled", false)
        .with_float("ssao/radius", 0.3)
        .with_float("ssao/power", 1.0)
        .with_float("ssao/bias", 0.0005)
        .with_float("ssao/intensity", 1.0)
        .with_options("ssao/quality", &QUALITY, "LOW")
        .with_float("ssao/resolution", 0.5)
}

fn build_depth_and_reflection_schema(schema: ParamSchema) -> ParamSchema {
    schema
        .with_bool("depthOfField/enabled", false)
        .with_float("depthOfField/cocScale", 10.0)
        .with_float("depthOfField/cocAspectRatio", 1.0)
        .with_float("depthOfField/maxApertureDiameter", 1.0)
        .with_options("depthOfField/filter", &["MEDIAN", "BOX", "NONE"], "MEDIAN")
        .with_bool("depthOfField/nativeResolution", true)
        .with_float("depthOfField/maxForegroundCoc", 32.0)
        .with_float("depthOfField/maxBackgroundCoc", 32.0)
        .with_int("depthOfField/foregroundRingCount", 0, "0,32,1")
        .with_int("depthOfField/backgroundRingCount", 0, "0,32,1")
        .with_int("depthOfField/fastGatherRingCount", 0, "0,32,1")
        .with_bool("screenSpaceReflections/enabled", false)
        .with_float("screenSpaceReflections/thickness", 0.1)
        .with_float("screenSpaceReflections/bias", 0.01)
        .with_float("screenSpaceReflections/maxDistance", 3.0)
        .with_float("screenSpaceReflections/stride", 2.0)
        .with_bool("msaa/enabled", false)
        .with_int("msaa/sampleCount", 4, "1,8,1")
        .with_bool("taa/enabled", false)
        .with_float("taa/feedback", 0.12)
        .with_float("taa/filterWidth", 1.0)
        .with_float("taa/sharpness", 0.0)
}

pub(crate) fn select_render_settings_schema() -> ParamSchema {
    let basics = ParamSchema::new()
        .with_options("antiAliasing", &["FXAA", "NONE"], "FXAA")
        .with_options("dithering", &["TEMPORAL", "NONE"], "TEMPORAL")
        .with_bool("postProcessing", true)
        .with_bool("shadowingEnabled", true)
        .with_options("shadowType", &["PCF", "VSM", "PCSS"], "PCF");
    build_depth_and_reflection_schema(build_tone_and_ssao_schema(build_post_effect_schema(basics)))
}
