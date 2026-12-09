package com.flipperdevices.scenekit.core.model

public data class RenderSettings(
    val preset: Preset = Preset.SCENE,
    val renderScale: Float = 1f,
    val targetFps: Int? = null,
    val dynamicResolution: DynamicResolution? = null,
    val frameRate: FrameRate? = null,
    val quality: Quality = Quality(),
) {
    public enum class Preset { SCENE, LOW, MEDIUM, HIGH, CUSTOM }

    public enum class Level { LOW, MEDIUM, HIGH, ULTRA }

    public enum class AntiAliasing { NONE, FXAA }

    public enum class Shadows { OFF, PCF, VSM, PCSS, PCFD }

    public data class DynamicResolution(
        val enabled: Boolean = true,
        val minScale: Float = 0.5f,
        val maxScale: Float = 1f,
        val sharpness: Float = 0.9f,
        val homogeneousScaling: Boolean = false,
        val quality: Level = Level.LOW,
    )

    public data class FrameRate(
        val interval: Int = 1,
        val headRoomRatio: Float = 0f,
        val scaleRate: Float = 1f / 8f,
        val history: Int = 15,
    )

    public data class Quality(
        val antiAliasing: AntiAliasing? = null,
        val msaaSamples: Int? = null,
        val taa: Boolean? = null,
        val ssao: Boolean? = null,
        val bloom: Boolean? = null,
        val shadows: Shadows? = null,
        val dithering: Boolean? = null,
        val hdrColorBuffer: Level? = null,
        val postProcessing: Boolean? = null,
    )

    public fun edited(): RenderSettings = copy(preset = Preset.CUSTOM)

    public companion object {
        public val MSAA_SAMPLES: List<Int> = listOf(1, 2, 4, 8)
        public val TARGET_FPS: List<Int> = listOf(15, 24, 30, 45, 60, 90, 120)

        public fun forPreset(preset: Preset): RenderSettings = when (preset) {
            Preset.SCENE, Preset.CUSTOM -> RenderSettings(preset = preset)
            Preset.LOW -> RenderSettings(
                preset = preset,
                renderScale = 0.5f,
                targetFps = 30,
                dynamicResolution = DynamicResolution(minScale = 0.5f),
                quality = Quality(
                    antiAliasing = AntiAliasing.NONE,
                    msaaSamples = 1,
                    taa = false,
                    ssao = false,
                    bloom = false,
                    shadows = Shadows.OFF,
                    dithering = false,
                    hdrColorBuffer = Level.LOW,
                    postProcessing = true,
                ),
            )

            Preset.MEDIUM -> RenderSettings(
                preset = preset,
                renderScale = 0.75f,
                dynamicResolution = DynamicResolution(minScale = 0.6f),
                quality = Quality(
                    antiAliasing = AntiAliasing.FXAA,
                    msaaSamples = 1,
                    taa = false,
                    ssao = false,
                    bloom = true,
                    shadows = Shadows.PCF,
                    dithering = true,
                    hdrColorBuffer = Level.MEDIUM,
                    postProcessing = true,
                ),
            )

            Preset.HIGH -> RenderSettings(
                preset = preset,
                dynamicResolution = DynamicResolution(enabled = false),
                quality = Quality(
                    antiAliasing = AntiAliasing.FXAA,
                    msaaSamples = 4,
                    taa = false,
                    ssao = true,
                    bloom = true,
                    shadows = Shadows.PCF,
                    dithering = true,
                    hdrColorBuffer = Level.HIGH,
                    postProcessing = true,
                ),
            )
        }
    }
}
