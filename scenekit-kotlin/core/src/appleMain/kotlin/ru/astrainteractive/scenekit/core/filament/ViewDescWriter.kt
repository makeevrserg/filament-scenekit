package ru.astrainteractive.scenekit.core.filament

import kotlinx.cinterop.set
import ru.astrainteractive.scenekit.filamentapple.SKFViewDesc
import sceneapi.v1.AntiAliasing
import sceneapi.v1.DepthOfFieldFilter
import sceneapi.v1.Dithering
import sceneapi.v1.ViewDesc

private const val UNSET_INT = Int.MIN_VALUE
private const val UNSET_FLAG: Byte = -1

private fun Float?.orUnset(): Float = this ?: Float.NaN

private fun Int?.orUnset(): Int = this ?: UNSET_INT

private fun Boolean?.toFlag(): Byte = when (this) {
    null -> UNSET_FLAG
    true -> 1
    false -> 0
}

internal fun SKFViewDesc.writeView(view: ViewDesc) {
    writeBloom(view)
    writeFog(view)
    writeVignette(view)
    writeSsao(view)
    writeDepthOfField(view)
    writeScreenSpaceReflections(view)
    writeDynamicResolution(view)
    writeShadows(view)
    writeAntiAliasing(view)
    antiAliasingNone = view.anti_aliasing == AntiAliasing.ANTI_ALIASING_NONE
    ditheringNone = view.dithering == Dithering.DITHERING_NONE
    postProcessing = view.post_processing
    shadowingEnabled = view.shadowing_enabled
    shadowType = view.shadow_type.value
}

private fun SKFViewDesc.writeBloom(view: ViewDesc) {
    val bloom = view.bloom ?: return
    hasBloom = true
    bloomEnabled = bloom.enabled
    bloomStrength = bloom.strength.orUnset()
    bloomResolution = bloom.resolution.orUnset()
    bloomLevels = bloom.levels.orUnset()
    bloomThreshold = bloom.threshold.toFlag()
    bloomHighlight = bloom.highlight.orUnset()
    bloomQuality = bloom.quality.value
    bloomLensFlare = bloom.lens_flare
}

private fun SKFViewDesc.writeFog(view: ViewDesc) {
    val fog = view.fog ?: return
    hasFog = true
    fogEnabled = fog.enabled
    fogDistance = fog.distance.orUnset()
    fogMaximumOpacity = fog.maximum_opacity.orUnset()
    fogHeight = fog.height.orUnset()
    fogHeightFalloff = fog.height_falloff.orUnset()
    fogDensity = fog.density.orUnset()
    val color = fog.color
    hasFogColor = color != null
    if (color != null) {
        fogColor[0] = color.r
        fogColor[1] = color.g
        fogColor[2] = color.b
    }
    fogColorFromIbl = fog.fog_color_from_ibl
}

private fun SKFViewDesc.writeVignette(view: ViewDesc) {
    val vignette = view.vignette ?: return
    hasVignette = true
    vignetteEnabled = vignette.enabled
    vignetteMidPoint = vignette.mid_point.orUnset()
    vignetteRoundness = vignette.roundness.orUnset()
    vignetteFeather = vignette.feather.orUnset()
    val color = vignette.color
    hasVignetteColor = color != null
    if (color != null) {
        vignetteColor[0] = color.r
        vignetteColor[1] = color.g
        vignetteColor[2] = color.b
    }
}

private fun SKFViewDesc.writeSsao(view: ViewDesc) {
    val ssao = view.ssao ?: return
    hasSsao = true
    ssaoEnabled = ssao.enabled
    ssaoRadius = ssao.radius.orUnset()
    ssaoPower = ssao.power.orUnset()
    ssaoBias = ssao.bias.orUnset()
    ssaoIntensity = ssao.intensity.orUnset()
    ssaoResolution = ssao.resolution.orUnset()
    ssaoQuality = ssao.quality.value
}

private fun SKFViewDesc.writeDepthOfField(view: ViewDesc) {
    val dof = view.depth_of_field ?: return
    hasDof = true
    dofEnabled = dof.enabled
    dofCocScale = dof.coc_scale.orUnset()
    dofCocAspectRatio = dof.coc_aspect_ratio.orUnset()
    dofMaxApertureDiameter = dof.max_aperture_diameter.orUnset()
    dofNativeResolution = dof.native_resolution.toFlag()
    dofFilterNone = dof.filter == DepthOfFieldFilter.DEPTH_OF_FIELD_FILTER_NONE
    dofMaxForegroundCoc = dof.max_foreground_coc
    dofMaxBackgroundCoc = dof.max_background_coc
    dofForegroundRingCount = dof.foreground_ring_count
    dofBackgroundRingCount = dof.background_ring_count
    dofFastGatherRingCount = dof.fast_gather_ring_count
}

private fun SKFViewDesc.writeScreenSpaceReflections(view: ViewDesc) {
    val ssr = view.screen_space_reflections ?: return
    hasSsr = true
    ssrEnabled = ssr.enabled
    ssrThickness = ssr.thickness.orUnset()
    ssrBias = ssr.bias.orUnset()
    ssrMaxDistance = ssr.max_distance.orUnset()
    ssrStride = ssr.stride.orUnset()
}

private fun SKFViewDesc.writeDynamicResolution(view: ViewDesc) {
    val resolution = view.dynamic_resolution ?: return
    hasDynamicResolution = true
    dynamicResolutionEnabled = resolution.enabled
    dynamicResolutionMinScale = resolution.min_scale.orUnset()
    dynamicResolutionMaxScale = resolution.max_scale.orUnset()
    dynamicResolutionQuality = resolution.quality.value
}

private fun SKFViewDesc.writeShadows(view: ViewDesc) {
    view.vsm_shadow?.let { vsm ->
        hasVsm = true
        vsmAnisotropy = vsm.anisotropy.orUnset()
        vsmMipmapping = vsm.mipmapping.toFlag()
        vsmMsaaSamples = vsm.msaa_samples.orUnset()
        vsmHighPrecision = vsm.high_precision.toFlag()
        vsmMinVarianceScale = vsm.min_variance_scale.orUnset()
        vsmLightBleedReduction = vsm.light_bleed_reduction.orUnset()
    }
    view.soft_shadow?.let { soft ->
        hasSoftShadow = true
        softShadowPenumbraScale = soft.penumbra_scale.orUnset()
        softShadowPenumbraRatioScale = soft.penumbra_ratio_scale.orUnset()
    }
}

private fun SKFViewDesc.writeAntiAliasing(view: ViewDesc) {
    view.msaa?.let { msaa ->
        hasMsaa = true
        msaaEnabled = msaa.enabled
        msaaSampleCount = msaa.sample_count.orUnset()
    }
    view.taa?.let { taa ->
        hasTaa = true
        taaEnabled = taa.enabled
        taaFeedback = taa.feedback.orUnset()
        taaFilterWidth = taa.filter_width.orUnset()
        taaSharpness = taa.sharpness.orUnset()
    }
}
