use crate::v1::{
    AntiAliasing, BloomDesc, DepthOfFieldDesc, DepthOfFieldFilter, Dithering,
    DynamicResolutionDesc, EnvironmentDesc, FogDesc, IblDesc, MsaaDesc, QualityLevel, Rgb,
    ScreenSpaceReflectionsDesc, ShadowType, SoftShadowDesc, SsaoDesc, TaaDesc, ToneMapperOperator,
    ToneMappingDesc, ViewDesc, VignetteDesc, VsmShadowDesc,
};
use serde_json::Value;

const DEFAULT_IBL_INTENSITY: f32 = 30000.0;

fn find_section<'a>(settings: &'a Value, name: &str) -> Option<&'a Value> {
    settings.get(name).filter(|section| section.is_object())
}

fn find_float(object: &Value, key: &str) -> Option<f32> {
    object.get(key)?.as_f64().map(|number| number as f32)
}

fn find_count(object: &Value, key: &str) -> Option<i32> {
    find_float(object, key).map(|number| number as i32)
}

fn find_flag(object: &Value, key: &str) -> Option<bool> {
    object.get(key)?.as_bool()
}

fn find_text<'a>(object: &'a Value, key: &str) -> Option<&'a str> {
    object.get(key)?.as_str()
}

fn find_rgb(object: &Value, key: &str) -> Option<Rgb> {
    let numbers: Vec<f32> = object
        .get(key)?
        .as_array()?
        .iter()
        .filter_map(Value::as_f64)
        .map(|number| number as f32)
        .collect();
    match numbers.as_slice() {
        [red, green, blue, ..] => Some(Rgb {
            r: *red,
            g: *green,
            b: *blue,
        }),
        _ => None,
    }
}

fn is_named(name: Option<&str>, expected: &str) -> bool {
    name.is_some_and(|name| name.eq_ignore_ascii_case(expected))
}

fn select_quality(name: Option<&str>) -> QualityLevel {
    match name.map(str::to_uppercase).as_deref() {
        Some("MEDIUM") => QualityLevel::Medium,
        Some("HIGH") => QualityLevel::High,
        Some("ULTRA") => QualityLevel::Ultra,
        _ => QualityLevel::Low,
    }
}

fn select_depth_of_field_filter(name: Option<&str>) -> DepthOfFieldFilter {
    if is_named(name, "NONE") {
        DepthOfFieldFilter::None
    } else {
        DepthOfFieldFilter::Median
    }
}

fn select_anti_aliasing(name: Option<&str>) -> AntiAliasing {
    if is_named(name, "NONE") {
        AntiAliasing::None
    } else {
        AntiAliasing::Fxaa
    }
}

fn select_dithering(name: Option<&str>) -> Dithering {
    if is_named(name, "NONE") {
        Dithering::None
    } else {
        Dithering::Temporal
    }
}

fn select_shadow_type(name: Option<&str>) -> ShadowType {
    match name.map(str::to_uppercase).as_deref() {
        Some("VSM") => ShadowType::Vsm,
        Some("DPCF") => ShadowType::Dpcf,
        Some("PCSS") => ShadowType::Pcss,
        Some("PCF_D" | "PCFD") => ShadowType::Pcfd,
        _ => ShadowType::Pcf,
    }
}

fn select_tone_mapper(name: Option<&str>) -> ToneMapperOperator {
    match name
        .map(|operator| operator.to_uppercase().replace('_', ""))
        .as_deref()
    {
        Some("ACESLEGACY") => ToneMapperOperator::AcesLegacy,
        Some("FILMIC") => ToneMapperOperator::Filmic,
        Some("LINEAR") => ToneMapperOperator::Linear,
        Some("PBRNEUTRAL") => ToneMapperOperator::PbrNeutral,
        Some("AGX") => ToneMapperOperator::Agx,
        Some("GENERIC") => ToneMapperOperator::Generic,
        _ => ToneMapperOperator::Aces,
    }
}

fn describe_bloom(section: &Value) -> BloomDesc {
    BloomDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        strength: find_float(section, "strength"),
        resolution: find_count(section, "resolution"),
        levels: find_count(section, "levels"),
        threshold: find_flag(section, "threshold"),
        highlight: find_float(section, "highlight"),
        quality: i32::from(select_quality(find_text(section, "quality"))),
        lens_flare: find_flag(section, "lensFlare").unwrap_or(false),
    }
}

fn describe_fog(section: &Value) -> FogDesc {
    FogDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        distance: find_float(section, "distance"),
        maximum_opacity: find_float(section, "maximumOpacity"),
        height: find_float(section, "height"),
        height_falloff: find_float(section, "heightFalloff"),
        density: find_float(section, "density"),
        color: find_rgb(section, "color"),
        fog_color_from_ibl: find_flag(section, "fogColorFromIbl").unwrap_or(false),
    }
}

fn describe_vignette(section: &Value) -> VignetteDesc {
    VignetteDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        mid_point: find_float(section, "midPoint"),
        roundness: find_float(section, "roundness"),
        feather: find_float(section, "feather"),
        color: find_rgb(section, "color"),
    }
}

fn describe_ssao(section: &Value) -> SsaoDesc {
    SsaoDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        radius: find_float(section, "radius"),
        power: find_float(section, "power"),
        bias: find_float(section, "bias"),
        intensity: find_float(section, "intensity"),
        resolution: find_float(section, "resolution"),
        quality: i32::from(select_quality(find_text(section, "quality"))),
    }
}

fn describe_depth_of_field(section: &Value) -> DepthOfFieldDesc {
    DepthOfFieldDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        coc_scale: find_float(section, "cocScale"),
        coc_aspect_ratio: find_float(section, "cocAspectRatio"),
        max_aperture_diameter: find_float(section, "maxApertureDiameter"),
        native_resolution: find_flag(section, "nativeResolution"),
        filter: i32::from(select_depth_of_field_filter(find_text(section, "filter"))),
        max_foreground_coc: find_count(section, "maxForegroundCoc").unwrap_or(0),
        max_background_coc: find_count(section, "maxBackgroundCoc").unwrap_or(0),
        foreground_ring_count: find_count(section, "foregroundRingCount").unwrap_or(0),
        background_ring_count: find_count(section, "backgroundRingCount").unwrap_or(0),
        fast_gather_ring_count: find_count(section, "fastGatherRingCount").unwrap_or(0),
    }
}

fn describe_screen_space_reflections(section: &Value) -> ScreenSpaceReflectionsDesc {
    ScreenSpaceReflectionsDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        thickness: find_float(section, "thickness"),
        bias: find_float(section, "bias"),
        max_distance: find_float(section, "maxDistance"),
        stride: find_float(section, "stride"),
    }
}

fn describe_dynamic_resolution(section: &Value) -> DynamicResolutionDesc {
    DynamicResolutionDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        min_scale: find_float(section, "minScale"),
        max_scale: find_float(section, "maxScale"),
        quality: i32::from(select_quality(find_text(section, "quality"))),
    }
}

fn describe_vsm_shadow(section: &Value) -> VsmShadowDesc {
    VsmShadowDesc {
        anisotropy: find_count(section, "anisotropy"),
        mipmapping: find_flag(section, "mipmapping"),
        msaa_samples: find_count(section, "msaaSamples"),
        high_precision: find_flag(section, "highPrecision"),
        min_variance_scale: find_float(section, "minVarianceScale"),
        light_bleed_reduction: find_float(section, "lightBleedReduction"),
    }
}

fn describe_soft_shadow(section: &Value) -> SoftShadowDesc {
    SoftShadowDesc {
        penumbra_scale: find_float(section, "penumbraScale"),
        penumbra_ratio_scale: find_float(section, "penumbraRatioScale"),
    }
}

fn describe_msaa(section: &Value) -> MsaaDesc {
    MsaaDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        sample_count: find_count(section, "sampleCount"),
    }
}

fn describe_taa(section: &Value) -> TaaDesc {
    TaaDesc {
        enabled: find_flag(section, "enabled").unwrap_or(false),
        feedback: find_float(section, "feedback"),
        filter_width: find_float(section, "filterWidth"),
        sharpness: find_float(section, "sharpness"),
    }
}

fn describe_tone_mapping(section: Option<&Value>) -> ToneMappingDesc {
    let operator = section.and_then(|tone| find_text(tone, "operator"));
    ToneMappingDesc {
        tone_mapper: i32::from(select_tone_mapper(operator)),
        exposure: section
            .and_then(|tone| find_float(tone, "exposure"))
            .unwrap_or(0.0),
        luminance_scaling: section
            .and_then(|tone| find_flag(tone, "luminanceScaling"))
            .unwrap_or(false),
        gamut_mapping: section
            .and_then(|tone| find_flag(tone, "gamutMapping"))
            .unwrap_or(false),
    }
}

fn find_source_type(environment: &Value) -> Option<&str> {
    find_text(environment.get("source")?, "type")
}

fn describe_ibl(environment: &Value) -> Option<IblDesc> {
    let uid = find_text(environment.get("source")?, "uid")?;
    Some(IblDesc {
        uid: uid.to_string(),
        lights: find_flag(environment, "lights").unwrap_or(true),
        visible: find_flag(environment, "visible").unwrap_or(false),
        intensity: find_float(environment, "intensity").unwrap_or(DEFAULT_IBL_INTENSITY),
    })
}

pub(crate) fn describe_view(settings: &Value) -> ViewDesc {
    ViewDesc {
        bloom: find_section(settings, "bloom").map(describe_bloom),
        fog: find_section(settings, "fog").map(describe_fog),
        vignette: find_section(settings, "vignette").map(describe_vignette),
        ssao: find_section(settings, "ssao").map(describe_ssao),
        depth_of_field: find_section(settings, "depthOfField").map(describe_depth_of_field),
        screen_space_reflections: find_section(settings, "screenSpaceReflections")
            .map(describe_screen_space_reflections),
        dynamic_resolution: find_section(settings, "dynamicResolution")
            .map(describe_dynamic_resolution),
        vsm_shadow: find_section(settings, "vsmShadowOptions").map(describe_vsm_shadow),
        soft_shadow: find_section(settings, "softShadowOptions").map(describe_soft_shadow),
        msaa: find_section(settings, "msaa").map(describe_msaa),
        taa: find_section(settings, "taa").map(describe_taa),
        anti_aliasing: i32::from(select_anti_aliasing(find_text(settings, "antiAliasing"))),
        dithering: i32::from(select_dithering(find_text(settings, "dithering"))),
        post_processing: find_flag(settings, "postProcessing").unwrap_or(true),
        shadowing_enabled: find_flag(settings, "shadowingEnabled").unwrap_or(true),
        shadow_type: i32::from(select_shadow_type(find_text(settings, "shadowType"))),
        tone_mapping: Some(describe_tone_mapping(find_section(settings, "toneMapping"))),
    }
}

pub(crate) fn describe_environment(environments: &[Value]) -> EnvironmentDesc {
    let clear_color = environments
        .iter()
        .find(|environment| {
            find_flag(environment, "visible") == Some(true)
                && find_source_type(environment) == Some("color")
        })
        .and_then(|environment| find_rgb(environment.get("source")?, "color"));
    let ibl = environments
        .iter()
        .filter(|environment| find_source_type(environment) == Some("custom"))
        .filter_map(describe_ibl)
        .collect();
    EnvironmentDesc { clear_color, ibl }
}
