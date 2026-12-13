package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.View
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.isFogDisabled
import ru.astrainteractive.scenekit.core.util.toFilamentQuality
import ru.astrainteractive.scenekit.core.util.toOpaqueRgba
import sceneapi.v1.AntiAliasing
import sceneapi.v1.DepthOfFieldFilter
import sceneapi.v1.Dithering
import sceneapi.v1.ShadowType
import sceneapi.v1.ViewDesc

private const val MAX_COC = 32
private const val MAX_RINGS = 17

private fun View.applyPostEffects(desc: ViewDesc, options: RenderOptions) {
    val bloom = desc.bloom
    if (bloom != null) {
        val opts = View.BloomOptions()
        opts.enabled = bloom.enabled
        opts.strength = bloom.strength ?: opts.strength
        opts.resolution = bloom.resolution ?: opts.resolution
        opts.levels = bloom.levels ?: opts.levels
        opts.threshold = bloom.threshold ?: opts.threshold
        opts.highlight = bloom.highlight ?: opts.highlight
        opts.quality = bloom.quality.toFilamentQuality()
        opts.lensFlare = bloom.lens_flare
        bloomOptions = opts
    }
    val fog = desc.fog
    if (fog != null) {
        val opts = View.FogOptions()
        opts.enabled = fog.enabled && !options.isFogDisabled
        opts.distance = fog.distance ?: opts.distance
        opts.maximumOpacity = fog.maximum_opacity ?: opts.maximumOpacity
        opts.height = fog.height ?: opts.height
        opts.heightFalloff = fog.height_falloff ?: opts.heightFalloff
        opts.density = fog.density ?: opts.density
        opts.color = fog.color?.let { rgb ->
            floatArrayOf(
                rgb.r,
                rgb.g,
                rgb.b,
            )
        } ?: opts.color
        opts.fogColorFromIbl = fog.fog_color_from_ibl
        fogOptions = opts
    }
    val vignette = desc.vignette
    if (vignette != null) {
        val opts = View.VignetteOptions()
        opts.enabled = vignette.enabled
        opts.midPoint = vignette.mid_point ?: opts.midPoint
        opts.roundness = vignette.roundness ?: opts.roundness
        opts.feather = vignette.feather ?: opts.feather
        val vignetteColor = vignette.color
        if (vignetteColor != null) opts.color = vignetteColor.toOpaqueRgba()
        vignetteOptions = opts
    }
}

private fun View.applyScreenSpaceEffects(desc: ViewDesc) {
    val ssao = desc.ssao
    if (ssao != null) {
        val opts = View.AmbientOcclusionOptions()
        opts.enabled = ssao.enabled
        opts.radius = ssao.radius ?: opts.radius
        opts.power = ssao.power ?: opts.power
        opts.bias = ssao.bias ?: opts.bias
        opts.intensity = ssao.intensity ?: opts.intensity
        opts.resolution = ssao.resolution ?: opts.resolution
        opts.quality = ssao.quality.toFilamentQuality()
        ambientOcclusionOptions = opts
    }
    val dof = desc.depth_of_field
    if (dof != null) {
        val opts = View.DepthOfFieldOptions()
        opts.enabled = dof.enabled
        opts.cocScale = dof.coc_scale ?: opts.cocScale
        opts.cocAspectRatio = dof.coc_aspect_ratio ?: opts.cocAspectRatio
        opts.maxApertureDiameter = dof.max_aperture_diameter ?: opts.maxApertureDiameter
        opts.nativeResolution = dof.native_resolution ?: opts.nativeResolution
        val isNone = dof.filter == DepthOfFieldFilter.DEPTH_OF_FIELD_FILTER_NONE
        opts.filter = if (isNone) View.DepthOfFieldOptions.Filter.NONE else View.DepthOfFieldOptions.Filter.MEDIAN
        opts.maxForegroundCOC = minOf(dof.max_foreground_coc, MAX_COC)
        opts.maxBackgroundCOC = minOf(dof.max_background_coc, MAX_COC)
        opts.foregroundRingCount = minOf(dof.foreground_ring_count, MAX_RINGS)
        opts.backgroundRingCount = minOf(dof.background_ring_count, MAX_RINGS)
        opts.fastGatherRingCount = minOf(dof.fast_gather_ring_count, MAX_RINGS)
        depthOfFieldOptions = opts
    }
    val ssr = desc.screen_space_reflections
    if (ssr != null) {
        val opts = View.ScreenSpaceReflectionsOptions()
        opts.enabled = ssr.enabled
        opts.thickness = ssr.thickness ?: opts.thickness
        opts.bias = ssr.bias ?: opts.bias
        opts.maxDistance = ssr.max_distance ?: opts.maxDistance
        opts.stride = ssr.stride ?: opts.stride
        screenSpaceReflectionsOptions = opts
    }
}

private fun View.applySamplingAndShadows(desc: ViewDesc) {
    val dynRes = desc.dynamic_resolution
    if (dynRes != null) {
        val opts = View.DynamicResolutionOptions()
        opts.enabled = dynRes.enabled
        opts.minScale = dynRes.min_scale ?: opts.minScale
        opts.maxScale = dynRes.max_scale ?: opts.maxScale
        opts.quality = dynRes.quality.toFilamentQuality()
        dynamicResolutionOptions = opts
    }
    val vsm = desc.vsm_shadow
    if (vsm != null) {
        val opts = View.VsmShadowOptions()
        opts.anisotropy = vsm.anisotropy ?: opts.anisotropy
        opts.mipmapping = vsm.mipmapping ?: opts.mipmapping
        opts.msaaSamples = vsm.msaa_samples ?: opts.msaaSamples
        opts.highPrecision = vsm.high_precision ?: opts.highPrecision
        opts.minVarianceScale = vsm.min_variance_scale ?: opts.minVarianceScale
        opts.lightBleedReduction = vsm.light_bleed_reduction ?: opts.lightBleedReduction
        vsmShadowOptions = opts
    }
    val softShadow = desc.soft_shadow
    if (softShadow != null) {
        val opts = View.SoftShadowOptions()
        opts.penumbraScale = softShadow.penumbra_scale ?: opts.penumbraScale
        opts.penumbraRatioScale = softShadow.penumbra_ratio_scale ?: opts.penumbraRatioScale
        softShadowOptions = opts
    }
    val msaa = desc.msaa
    if (msaa != null) {
        val opts = View.MultiSampleAntiAliasingOptions()
        opts.enabled = msaa.enabled
        opts.sampleCount = msaa.sample_count ?: opts.sampleCount
        multiSampleAntiAliasingOptions = opts
    }
    val taa = desc.taa
    if (taa != null) {
        val opts = View.TemporalAntiAliasingOptions()
        opts.enabled = taa.enabled
        opts.feedback = taa.feedback ?: opts.feedback
        opts.filterWidth = taa.filter_width ?: opts.filterWidth
        opts.sharpness = taa.sharpness ?: opts.sharpness
        temporalAntiAliasingOptions = opts
    }
}

internal fun View.applyViewDesc(desc: ViewDesc, options: RenderOptions) {
    applyPostEffects(desc, options)
    applyScreenSpaceEffects(desc)
    applySamplingAndShadows(desc)
    val isNoAa = desc.anti_aliasing == AntiAliasing.ANTI_ALIASING_NONE
    antiAliasing = if (isNoAa) View.AntiAliasing.NONE else View.AntiAliasing.FXAA
    val isNoDither = desc.dithering == Dithering.DITHERING_NONE
    dithering = if (isNoDither) View.Dithering.NONE else View.Dithering.TEMPORAL
    isPostProcessingEnabled = desc.post_processing
    isShadowingEnabled = desc.shadowing_enabled
    shadowType = when (desc.shadow_type) {
        ShadowType.SHADOW_TYPE_PCF -> View.ShadowType.PCF
        ShadowType.SHADOW_TYPE_VSM -> View.ShadowType.VSM
        ShadowType.SHADOW_TYPE_DPCF -> View.ShadowType.DPCF
        ShadowType.SHADOW_TYPE_PCSS -> View.ShadowType.PCSS
        ShadowType.SHADOW_TYPE_PCFD -> View.ShadowType.PCFd
    }
}
