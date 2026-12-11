package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.RenderSettings
import com.google.android.filament.Renderer
import com.google.android.filament.View
import kotlin.math.abs


internal class RenderSettingsApplier(
    private val view: View,
    private val renderer: Renderer,
    private val scalesInView: Boolean,
) {
    private var baseline: Baseline? = null
    private var applied = RenderSettings()
    private var displayVsyncNanos = 0L

    fun apply(settings: RenderSettings, vsyncNanos: Long) {
        if (settings.quality == applied.quality && settings.dynamicResolution == applied.dynamicResolution && settings.frameRate == applied.frameRate && settings.renderScale == applied.renderScale) {
            if (needsDisplayInfo(settings) && abs(vsyncNanos - displayVsyncNanos) * VSYNC_RESEND_RATIO > displayVsyncNanos) sendDisplayInfo(vsyncNanos)
            return
        }
        val base = baseline ?: Baseline(view).also { baseline = it }
        applyQuality(settings.quality, base)
        applyDynamicResolution(scaled(settings.dynamicResolution, settings.renderScale) ?: base.dynamicResolution)
        applyFrameRate(settings, vsyncNanos)
        applied = settings
    }

    private fun applyQuality(quality: RenderSettings.Quality, base: Baseline) {
        view.antiAliasing = quality.antiAliasing?.let { View.AntiAliasing.valueOf(it.name) } ?: base.antiAliasing
        view.multiSampleAntiAliasingOptions = view.multiSampleAntiAliasingOptions.apply {
            enabled = quality.msaaSamples?.let { it > 1 } ?: base.msaaEnabled
            sampleCount = quality.msaaSamples?.takeIf { it > 1 } ?: base.msaaSamples
        }
        view.temporalAntiAliasingOptions = view.temporalAntiAliasingOptions.apply { enabled = quality.taa ?: base.taa }
        view.ambientOcclusionOptions = view.ambientOcclusionOptions.apply { enabled = quality.ssao ?: base.ssao }
        applyBloom(quality, base)
        view.fogOptions = view.fogOptions.apply {
            enabled = quality.fog ?: base.fog
            fogColorFromIbl = quality.fogColorFromIbl ?: base.fogColorFromIbl
        }
        view.vignetteOptions = view.vignetteOptions.apply { enabled = quality.vignette ?: base.vignette }
        view.isShadowingEnabled = quality.shadows?.let { it != RenderSettings.Shadows.OFF } ?: base.shadowing
        view.shadowType = when (quality.shadows) {
            null, RenderSettings.Shadows.OFF -> base.shadowType
            RenderSettings.Shadows.PCF -> View.ShadowType.PCF
            RenderSettings.Shadows.VSM -> View.ShadowType.VSM
            RenderSettings.Shadows.PCSS -> View.ShadowType.PCSS
            RenderSettings.Shadows.PCFD -> View.ShadowType.PCFd
        }
        view.dithering = quality.dithering?.let { if (it) View.Dithering.TEMPORAL else View.Dithering.NONE } ?: base.dithering
        view.renderQuality = view.renderQuality.apply {
            hdrColorBuffer = quality.hdrColorBuffer?.let { View.QualityLevel.valueOf(it.name) } ?: base.hdrColorBuffer
        }
        view.isPostProcessingEnabled = quality.postProcessing ?: base.postProcessing
    }

    private fun applyBloom(settings: RenderSettings.Quality, base: Baseline) {
        val tuning = settings.bloomOptions
        val bloomLevels = (tuning?.levels ?: base.bloomLevels).coerceIn(MIN_BLOOM_LEVELS, MAX_BLOOM_LEVELS)
        val bloomResolution = (tuning?.resolution ?: base.bloomResolution).coerceIn(1 shl bloomLevels, MAX_BLOOM_RESOLUTION)
        view.bloomOptions = view.bloomOptions.apply {
            enabled = settings.bloom ?: base.bloom
            levels = bloomLevels
            resolution = bloomResolution
            quality = tuning?.quality?.let { View.QualityLevel.valueOf(it.name) } ?: base.bloomQuality
            lensFlare = tuning?.lensFlare ?: base.bloomLensFlare
        }
    }

    private fun scaled(resolution: RenderSettings.DynamicResolution?, renderScale: Float): RenderSettings.DynamicResolution? {
        if (!scalesInView || renderScale >= 1f) return resolution
        val requested = resolution?.takeIf { it.enabled } ?: return RenderSettings.DynamicResolution(minScale = renderScale, maxScale = renderScale)
        return requested.copy(minScale = requested.minScale * renderScale, maxScale = requested.maxScale * renderScale)
    }

    private fun applyDynamicResolution(resolution: RenderSettings.DynamicResolution) {
        view.dynamicResolutionOptions = View.DynamicResolutionOptions().apply {
            enabled = resolution.enabled
            minScale = resolution.minScale
            maxScale = resolution.maxScale
            sharpness = resolution.sharpness
            homogeneousScaling = resolution.homogeneousScaling
            quality = View.QualityLevel.valueOf(resolution.quality.name)
        }
    }

    private fun applyFrameRate(settings: RenderSettings, vsyncNanos: Long) {
        val rate = settings.frameRate
        renderer.setFrameRateOptions(
            rate?.let { Renderer.FrameRateOptions(it.headRoomRatio, it.scaleRate, it.history, it.interval) } ?: Renderer.FrameRateOptions(),
        )
        if (needsDisplayInfo(settings)) {
            sendDisplayInfo(vsyncNanos)
        } else if (needsDisplayInfo(applied)) {
            renderer.setDisplayInfo(Renderer.DisplayInfo())
            displayVsyncNanos = 0L
        }
    }

    private fun needsDisplayInfo(settings: RenderSettings): Boolean = settings.frameRate != null || settings.dynamicResolution != null

    private fun sendDisplayInfo(vsyncNanos: Long) {
        renderer.setDisplayInfo(Renderer.DisplayInfo(NANOS_PER_SECOND / vsyncNanos, 0L, 0L))
        displayVsyncNanos = vsyncNanos
    }

    private class Baseline(view: View) {
        val antiAliasing: View.AntiAliasing = view.antiAliasing
        val msaaEnabled = view.multiSampleAntiAliasingOptions.enabled
        val msaaSamples = view.multiSampleAntiAliasingOptions.sampleCount
        val taa = view.temporalAntiAliasingOptions.enabled
        val ssao = view.ambientOcclusionOptions.enabled
        val bloom = view.bloomOptions.enabled
        val bloomLevels = view.bloomOptions.levels
        val bloomResolution = view.bloomOptions.resolution
        val bloomQuality: View.QualityLevel = view.bloomOptions.quality
        val bloomLensFlare = view.bloomOptions.lensFlare
        val fog = view.fogOptions.enabled
        val fogColorFromIbl = view.fogOptions.fogColorFromIbl
        val vignette = view.vignetteOptions.enabled
        val shadowing = view.isShadowingEnabled
        val shadowType: View.ShadowType = view.shadowType
        val dithering: View.Dithering = view.dithering
        val hdrColorBuffer: View.QualityLevel = view.renderQuality.hdrColorBuffer
        val postProcessing = view.isPostProcessingEnabled
        val dynamicResolution = view.dynamicResolutionOptions.let {
            RenderSettings.DynamicResolution(
                enabled = it.enabled,
                minScale = it.minScale,
                maxScale = it.maxScale,
                sharpness = it.sharpness,
                homogeneousScaling = it.homogeneousScaling,
                quality = RenderSettings.Level.valueOf(it.quality.name),
            )
        }
    }

    private companion object {
        const val NANOS_PER_SECOND = 1_000_000_000f
        const val VSYNC_RESEND_RATIO = 20
        const val MIN_BLOOM_LEVELS = 1
        const val MAX_BLOOM_LEVELS = 11
        const val MAX_BLOOM_RESOLUTION = 2048
    }
}
