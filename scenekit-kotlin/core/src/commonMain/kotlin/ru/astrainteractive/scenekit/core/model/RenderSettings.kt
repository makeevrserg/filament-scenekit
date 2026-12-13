package ru.astrainteractive.scenekit.core.model

public data class RenderSettings(
    val preset: Preset,
    val renderScale: Float,
    val targetFps: Int?,
    val dynamicResolution: DynamicResolution?,
    val frameRate: FrameRate?,
    val quality: Quality,
    val renderOnlyVisible: Boolean,
    val surfaceType: SurfaceType,
    val debugLogs: Boolean,
) {
    public enum class Preset { SCENE, LOW, MEDIUM, HIGH, CUSTOM }

    public enum class Level { LOW, MEDIUM, HIGH, ULTRA }

    public enum class AntiAliasing { NONE, FXAA }

    public enum class Shadows { OFF, PCF, VSM, PCSS, PCFD }

    public enum class SurfaceType { TEXTURE_VIEW, SURFACE_VIEW }

    public data class DynamicResolution(
        val enabled: Boolean,
        val minScale: Float,
        val maxScale: Float,
        val sharpness: Float,
        val homogeneousScaling: Boolean,
        val quality: Level,
    ) {
        public companion object {
            public val DEFAULT: DynamicResolution = DynamicResolution(
                enabled = true,
                minScale = 0.5f,
                maxScale = 1f,
                sharpness = 0.9f,
                homogeneousScaling = false,
                quality = Level.LOW,
            )
        }
    }

    public data class FrameRate(
        val interval: Int,
        val headRoomRatio: Float,
        val scaleRate: Float,
        val history: Int,
    ) {
        public companion object {
            public val DEFAULT: FrameRate = FrameRate(
                interval = 1,
                headRoomRatio = 0f,
                scaleRate = 1f / 8f,
                history = 15,
            )
        }
    }

    public data class Bloom(
        val resolution: Int?,
        val levels: Int?,
        val quality: Level?,
        val lensFlare: Boolean?,
    ) {
        public companion object {
            public val DEFAULT: Bloom = Bloom(
                resolution = null,
                levels = null,
                quality = null,
                lensFlare = null,
            )
        }
    }

    public data class Quality(
        val antiAliasing: AntiAliasing?,
        val msaaSamples: Int?,
        val taa: Boolean?,
        val ssao: Boolean?,
        val bloom: Boolean?,
        val shadows: Shadows?,
        val dithering: Boolean?,
        val hdrColorBuffer: Level?,
        val postProcessing: Boolean?,
        val bloomOptions: Bloom?,
        val fog: Boolean?,
        val fogColorFromIbl: Boolean?,
        val vignette: Boolean?,
    ) {
        public companion object {
            public val DEFAULT: Quality = Quality(
                antiAliasing = null,
                msaaSamples = null,
                taa = null,
                ssao = null,
                bloom = null,
                shadows = null,
                dithering = null,
                hdrColorBuffer = null,
                postProcessing = null,
                bloomOptions = null,
                fog = null,
                fogColorFromIbl = null,
                vignette = null,
            )
        }
    }

    public companion object {
        public val MSAA_SAMPLES: List<Int> = listOf(
            1,
            2,
            4,
            8,
        )
        public val TARGET_FPS: List<Int> = listOf(
            15,
            24,
            30,
            45,
            60,
            90,
            120,
        )

        public val DEFAULT: RenderSettings = RenderSettings(
            preset = Preset.SCENE,
            renderScale = 1f,
            targetFps = null,
            dynamicResolution = null,
            frameRate = null,
            quality = Quality.DEFAULT,
            renderOnlyVisible = false,
            surfaceType = SurfaceType.TEXTURE_VIEW,
            debugLogs = false,
        )

        public val MAX_QUALITY: RenderSettings = DEFAULT.copy(
            preset = Preset.CUSTOM,
            quality = Quality.DEFAULT.copy(
                antiAliasing = AntiAliasing.FXAA,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                dithering = true,
                hdrColorBuffer = Level.HIGH,
                postProcessing = true,
            ),
        )

        public val BALANCED: RenderSettings = DEFAULT.copy(
            preset = Preset.CUSTOM,
            renderScale = 0.8f,
            quality = Quality.DEFAULT.copy(
                antiAliasing = AntiAliasing.FXAA,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                dithering = true,
                hdrColorBuffer = Level.MEDIUM,
                postProcessing = true,
                bloomOptions = Bloom(
                    resolution = 128,
                    levels = 6,
                    quality = Level.MEDIUM,
                    lensFlare = false,
                ),
            ),
        )

        public val PERFORMANCE: RenderSettings = DEFAULT.copy(
            preset = Preset.CUSTOM,
            renderScale = 0.65f,
            targetFps = 30,
            quality = Quality.DEFAULT.copy(
                antiAliasing = AntiAliasing.NONE,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                shadows = Shadows.OFF,
                dithering = false,
                hdrColorBuffer = Level.LOW,
                postProcessing = true,
                bloomOptions = Bloom(
                    resolution = 128,
                    levels = 5,
                    quality = Level.LOW,
                    lensFlare = false,
                ),
            ),
        )

        public val BATTERY_SAVER: RenderSettings = PERFORMANCE.copy(
            renderScale = 0.5f,
            targetFps = 20,
            quality = PERFORMANCE.quality.copy(bloom = false),
        )
    }
}
