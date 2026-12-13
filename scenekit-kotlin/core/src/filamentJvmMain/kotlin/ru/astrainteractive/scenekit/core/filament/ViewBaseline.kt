package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.View
import ru.astrainteractive.scenekit.core.model.RenderSettings

internal class ViewBaseline(view: View) {
    val antiAliasing: View.AntiAliasing = view.antiAliasing
    val isMsaaEnabled: Boolean = view.multiSampleAntiAliasingOptions.enabled
    val msaaSamples: Int = view.multiSampleAntiAliasingOptions.sampleCount
    val isTaaEnabled: Boolean = view.temporalAntiAliasingOptions.enabled
    val isSsaoEnabled: Boolean = view.ambientOcclusionOptions.enabled
    val isBloomEnabled: Boolean = view.bloomOptions.enabled
    val bloomLevels: Int = view.bloomOptions.levels
    val bloomResolution: Int = view.bloomOptions.resolution
    val bloomQuality: View.QualityLevel = view.bloomOptions.quality
    val isBloomLensFlare: Boolean = view.bloomOptions.lensFlare
    val isFogEnabled: Boolean = view.fogOptions.enabled
    val isFogColorFromIbl: Boolean = view.fogOptions.fogColorFromIbl
    val isVignetteEnabled: Boolean = view.vignetteOptions.enabled
    val isShadowingEnabled: Boolean = view.isShadowingEnabled
    val shadowType: View.ShadowType = view.shadowType
    val dithering: View.Dithering = view.dithering
    val hdrColorBuffer: View.QualityLevel = view.renderQuality.hdrColorBuffer
    val isPostProcessingEnabled: Boolean = view.isPostProcessingEnabled
    val dynamicResolution: RenderSettings.DynamicResolution = view.dynamicResolutionOptions.let { options ->
        RenderSettings.DynamicResolution(
            enabled = options.enabled,
            minScale = options.minScale,
            maxScale = options.maxScale,
            sharpness = options.sharpness,
            homogeneousScaling = options.homogeneousScaling,
            quality = RenderSettings.Level.valueOf(options.quality.name),
        )
    }
}
