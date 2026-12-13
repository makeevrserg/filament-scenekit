package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.RenderSettings

public fun RenderSettings.markEdited(): RenderSettings = copy(preset = RenderSettings.Preset.CUSTOM)

public fun RenderSettings.Preset.toRenderSettings(): RenderSettings {
    return when (this) {
        RenderSettings.Preset.SCENE, RenderSettings.Preset.CUSTOM -> RenderSettings.DEFAULT.copy(preset = this)
        RenderSettings.Preset.LOW -> RenderSettings.DEFAULT.copy(
            preset = this,
            renderScale = 0.5f,
            targetFps = 30,
            dynamicResolution = RenderSettings.DynamicResolution.DEFAULT.copy(minScale = 0.5f),
            quality = RenderSettings.Quality.DEFAULT.copy(
                antiAliasing = RenderSettings.AntiAliasing.NONE,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                bloom = false,
                shadows = RenderSettings.Shadows.OFF,
                dithering = false,
                hdrColorBuffer = RenderSettings.Level.LOW,
                postProcessing = true,
            ),
        )
        RenderSettings.Preset.MEDIUM -> RenderSettings.DEFAULT.copy(
            preset = this,
            renderScale = 0.75f,
            dynamicResolution = RenderSettings.DynamicResolution.DEFAULT.copy(minScale = 0.6f),
            quality = RenderSettings.Quality.DEFAULT.copy(
                antiAliasing = RenderSettings.AntiAliasing.FXAA,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                bloom = true,
                shadows = RenderSettings.Shadows.PCF,
                dithering = true,
                hdrColorBuffer = RenderSettings.Level.MEDIUM,
                postProcessing = true,
            ),
        )
        RenderSettings.Preset.HIGH -> RenderSettings.DEFAULT.copy(
            preset = this,
            dynamicResolution = RenderSettings.DynamicResolution.DEFAULT.copy(enabled = false),
            quality = RenderSettings.Quality.DEFAULT.copy(
                antiAliasing = RenderSettings.AntiAliasing.FXAA,
                msaaSamples = 4,
                taa = false,
                ssao = true,
                bloom = true,
                shadows = RenderSettings.Shadows.PCF,
                dithering = true,
                hdrColorBuffer = RenderSettings.Level.HIGH,
                postProcessing = true,
            ),
        )
    }
}
