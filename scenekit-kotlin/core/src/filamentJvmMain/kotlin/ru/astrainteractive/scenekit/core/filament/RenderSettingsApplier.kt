package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Renderer
import com.google.android.filament.View
import ru.astrainteractive.scenekit.core.model.RenderSettings
import kotlin.math.abs
import kotlin.time.Duration
import kotlin.time.DurationUnit

internal class RenderSettingsApplier(
    private val view: View,
    private val renderer: Renderer,
    private val scalesInView: Boolean,
) {
    private var baseline: ViewBaseline? = null
    private var applied: RenderSettings = RenderSettings.DEFAULT
    private var displayVsyncPeriod: Duration = Duration.ZERO

    private fun needsDisplayInfo(settings: RenderSettings): Boolean {
        return settings.frameRate != null || settings.dynamicResolution != null
    }

    private fun sendDisplayInfo(vsyncPeriod: Duration) {
        val refreshRate = if (vsyncPeriod > Duration.ZERO) {
            1.0.div(vsyncPeriod.toDouble(DurationUnit.SECONDS)).toFloat()
        } else {
            0f
        }
        renderer.setDisplayInfo(
            Renderer.DisplayInfo(
                refreshRate,
                0L,
                0L,
            ),
        )
        displayVsyncPeriod = vsyncPeriod
    }

    private fun applyQuality(quality: RenderSettings.Quality, base: ViewBaseline) {
        view.antiAliasing = quality.antiAliasing
            ?.let { antiAliasing -> View.AntiAliasing.valueOf(antiAliasing.name) }
            ?: base.antiAliasing
        val msaa = view.multiSampleAntiAliasingOptions
        msaa.enabled = quality.msaaSamples?.let { samples -> samples > 1 } ?: base.isMsaaEnabled
        msaa.sampleCount = quality.msaaSamples?.takeIf { samples -> samples > 1 } ?: base.msaaSamples
        view.multiSampleAntiAliasingOptions = msaa

        val taa = view.temporalAntiAliasingOptions
        taa.enabled = quality.taa ?: base.isTaaEnabled
        view.temporalAntiAliasingOptions = taa

        val ssao = view.ambientOcclusionOptions
        ssao.enabled = quality.ssao ?: base.isSsaoEnabled
        view.ambientOcclusionOptions = ssao

        val bloomTuning = quality.bloomOptions
        val bloomLevels = (bloomTuning?.levels ?: base.bloomLevels).coerceIn(MIN_BLOOM_LEVELS, MAX_BLOOM_LEVELS)
        val bloomResolution = (bloomTuning?.resolution ?: base.bloomResolution)
            .coerceIn(1 shl bloomLevels, MAX_BLOOM_RESOLUTION)
        val bloom = view.bloomOptions
        bloom.enabled = quality.bloom ?: base.isBloomEnabled
        bloom.levels = bloomLevels
        bloom.resolution = bloomResolution
        bloom.quality = bloomTuning?.quality
            ?.let { level -> View.QualityLevel.valueOf(level.name) }
            ?: base.bloomQuality
        bloom.lensFlare = bloomTuning?.lensFlare ?: base.isBloomLensFlare
        view.bloomOptions = bloom

        val fog = view.fogOptions
        fog.enabled = quality.fog ?: base.isFogEnabled
        fog.fogColorFromIbl = quality.fogColorFromIbl ?: base.isFogColorFromIbl
        view.fogOptions = fog

        val vignette = view.vignetteOptions
        vignette.enabled = quality.vignette ?: base.isVignetteEnabled
        view.vignetteOptions = vignette

        view.isShadowingEnabled = quality.shadows?.let { shadows -> shadows != RenderSettings.Shadows.OFF }
            ?: base.isShadowingEnabled
        view.shadowType = when (quality.shadows) {
            null, RenderSettings.Shadows.OFF -> base.shadowType
            RenderSettings.Shadows.PCF -> View.ShadowType.PCF
            RenderSettings.Shadows.VSM -> View.ShadowType.VSM
            RenderSettings.Shadows.PCSS -> View.ShadowType.PCSS
            RenderSettings.Shadows.PCFD -> View.ShadowType.PCFd
        }
        view.dithering = quality.dithering
            ?.let { isEnabled -> if (isEnabled) View.Dithering.TEMPORAL else View.Dithering.NONE }
            ?: base.dithering
        val renderQuality = view.renderQuality
        renderQuality.hdrColorBuffer = quality.hdrColorBuffer
            ?.let { level -> View.QualityLevel.valueOf(level.name) }
            ?: base.hdrColorBuffer
        view.renderQuality = renderQuality
        view.isPostProcessingEnabled = quality.postProcessing ?: base.isPostProcessingEnabled
    }

    fun apply(settings: RenderSettings, vsyncPeriod: Duration) {
        val isSameQuality = settings.quality == applied.quality
        val isSameResolution = settings.dynamicResolution == applied.dynamicResolution
        val isSameFrameRate = settings.frameRate == applied.frameRate
        val isSameScale = settings.renderScale == applied.renderScale
        if (isSameQuality && isSameResolution && isSameFrameRate && isSameScale) {
            val deltaNanos = abs(vsyncPeriod.inWholeNanoseconds - displayVsyncPeriod.inWholeNanoseconds)
            val isDriftSignificant = deltaNanos * VSYNC_RESEND_RATIO > displayVsyncPeriod.inWholeNanoseconds
            if (needsDisplayInfo(settings) && isDriftSignificant) sendDisplayInfo(vsyncPeriod)
            return
        }
        val base = baseline ?: ViewBaseline(view).also { created -> baseline = created }
        applyQuality(settings.quality, base)
        val scaledResolution = if (!scalesInView || settings.renderScale >= 1f) {
            settings.dynamicResolution
        } else {
            val requested = settings.dynamicResolution?.takeIf(RenderSettings.DynamicResolution::enabled)
            if (requested == null) {
                RenderSettings.DynamicResolution.DEFAULT.copy(
                    minScale = settings.renderScale,
                    maxScale = settings.renderScale,
                )
            } else {
                requested.copy(
                    minScale = requested.minScale * settings.renderScale,
                    maxScale = requested.maxScale * settings.renderScale,
                )
            }
        }
        val resolution = scaledResolution ?: base.dynamicResolution
        val dynamicResolution = View.DynamicResolutionOptions()
        dynamicResolution.enabled = resolution.enabled
        dynamicResolution.minScale = resolution.minScale
        dynamicResolution.maxScale = resolution.maxScale
        dynamicResolution.sharpness = resolution.sharpness
        dynamicResolution.homogeneousScaling = resolution.homogeneousScaling
        dynamicResolution.quality = View.QualityLevel.valueOf(resolution.quality.name)
        view.dynamicResolutionOptions = dynamicResolution
        val rate = settings.frameRate
        val frameRateOptions = if (rate != null) {
            Renderer.FrameRateOptions(
                rate.headRoomRatio,
                rate.scaleRate,
                rate.history,
                rate.interval,
            )
        } else {
            Renderer.FrameRateOptions()
        }
        renderer.setFrameRateOptions(frameRateOptions)
        if (needsDisplayInfo(settings)) {
            sendDisplayInfo(vsyncPeriod)
        } else if (needsDisplayInfo(applied)) {
            renderer.setDisplayInfo(Renderer.DisplayInfo())
            displayVsyncPeriod = Duration.ZERO
        }
        applied = settings
    }

    fun interface Factory {
        operator fun invoke(
            view: View,
            renderer: Renderer,
            scalesInView: Boolean,
        ): RenderSettingsApplier
    }

    private companion object {
        const val VSYNC_RESEND_RATIO = 20
        const val MIN_BLOOM_LEVELS = 1
        const val MAX_BLOOM_LEVELS = 11
        const val MAX_BLOOM_RESOLUTION = 2048
    }
}
