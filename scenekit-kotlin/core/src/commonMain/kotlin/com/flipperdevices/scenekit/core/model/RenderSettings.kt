package com.flipperdevices.scenekit.core.model

/**
 * Everything the library lets a caller choose about how one scene is rendered. The library applies exactly the
 * values it is given and never inspects the device.
 *
 * The default value renders the scene as authored: every nullable field means "keep what the scene says", so
 * `RenderSettings()` is today's look. Set a field to override the scene. [MAX_QUALITY], [BALANCED], [PERFORMANCE] and
 * [BATTERY_SAVER] are ready-made values to use as they are or to change with `copy(...)`.
 *
 * Apply with `SceneKitScene.setRenderSettings`; a change takes effect on the next drawn frame.
 *
 * @property renderScale fraction of the surface size the scene is drawn at before it is upscaled to the surface;
 * 1 draws at full size.
 * @property targetFps frames per second the scene is drawn at, or null to draw on every display frame. A rate that
 * divides the display rate (30 on 60, 90 and 120 Hz) keeps the cadence even.
 * @property dynamicResolution Filament dynamic resolution; null keeps the scene's own setting. With [renderScale]
 * below 1 and no dynamic resolution the scale is fixed.
 * @property frameRate Filament frame-rate options used by dynamic resolution; null keeps Filament's defaults.
 * @property quality post-processing and anti-aliasing overrides.
 * @property renderOnlyVisible when true the scene is drawn only while the host reports it visible; false draws
 * regardless. `SceneKitSceneView` reports it, a host that presents the scene itself calls `SceneKitScene.setVisible`.
 * @property surfaceType the Android surface the scene is presented on; read by the surface when the scene is attached.
 * @property debugLogs when true the scene prints its periodic diagnostics (SceneKitPacing, SceneKitFrameCost,
 * SceneKitLaneStall); false keeps them silent.
 */
public data class RenderSettings(
    val preset: Preset = Preset.SCENE,
    val renderScale: Float = 1f,
    val targetFps: Int? = null,
    val dynamicResolution: DynamicResolution? = null,
    val frameRate: FrameRate? = null,
    val quality: Quality = Quality(),
    val renderOnlyVisible: Boolean = false,
    val surfaceType: SurfaceType = SurfaceType.TEXTURE_VIEW,
    val debugLogs: Boolean = false,
) {
    public enum class Preset { SCENE, LOW, MEDIUM, HIGH, CUSTOM }

    public enum class Level { LOW, MEDIUM, HIGH, ULTRA }

    public enum class AntiAliasing { NONE, FXAA }

    public enum class Shadows { OFF, PCF, VSM, PCSS, PCFD }

    public enum class SurfaceType { TEXTURE_VIEW, SURFACE_VIEW }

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

    /**
     * Bloom parameters. A null field keeps the scene's value.
     *
     * @property resolution height in pixels of the largest bloom buffer, from 2^[levels] to 2048.
     * @property levels number of blur levels, 1 to 11; fewer levels give a tighter glow.
     * @property quality LOW uses a cheaper down-sampling filter, MEDIUM balances, HIGH raises the bloom resolution.
     * @property lensFlare screen-space lens flare.
     */
    public data class Bloom(
        val resolution: Int? = null,
        val levels: Int? = null,
        val quality: Level? = null,
        val lensFlare: Boolean? = null,
    )

    /**
     * Overrides of the scene's post-processing. A null field keeps the scene's value.
     *
     * @property bloom turns bloom on or off; [bloomOptions] tunes it.
     * @property fog turns fog on or off; fog and vignette are single analytic effects with no quality level.
     * @property fogColorFromIbl takes the fog colour from the environment light, which costs a texture read per pixel.
     * @property vignette turns the vignette on or off.
     * @property msaaSamples 1 disables MSAA; 2, 4 or 8 enable it.
     * @property hdrColorBuffer LOW and MEDIUM draw into an 11-11-10 bit float buffer, HIGH and ULTRA into 16-bit float.
     * @property postProcessing false skips every post-processing pass, bloom, vignette and tone mapping included.
     */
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
        val bloomOptions: Bloom? = null,
        val fog: Boolean? = null,
        val fogColorFromIbl: Boolean? = null,
        val vignette: Boolean? = null,
    )

    public fun edited(): RenderSettings = copy(preset = Preset.CUSTOM)

    public companion object {
        public val MSAA_SAMPLES: List<Int> = listOf(1, 2, 4, 8)
        public val TARGET_FPS: List<Int> = listOf(15, 24, 30, 45, 60, 90, 120)

        /** The scene as authored, drawn at full size on every display frame. */
        public val DEFAULT: RenderSettings = RenderSettings()

        /** The authored look written out explicitly: full size, every display frame, FXAA, dithering, 16-bit HDR. */
        public val MAX_QUALITY: RenderSettings = RenderSettings(
            preset = Preset.CUSTOM,
            quality = Quality(
                antiAliasing = AntiAliasing.FXAA,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                dithering = true,
                hdrColorBuffer = Level.HIGH,
                postProcessing = true,
            ),
        )

        /** 0.8 render scale, every display frame, 11-11-10 HDR, bloom at most 128 high. */
        public val BALANCED: RenderSettings = RenderSettings(
            preset = Preset.CUSTOM,
            renderScale = 0.8f,
            quality = Quality(
                antiAliasing = AntiAliasing.FXAA,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                dithering = true,
                hdrColorBuffer = Level.MEDIUM,
                postProcessing = true,
                bloomOptions = Bloom(resolution = 128, levels = 6, quality = Level.MEDIUM, lensFlare = false),
            ),
        )

        /** 0.65 render scale, 30 fps, no anti-aliasing or dithering, 11-11-10 HDR, no shadows, cheap bloom. */
        public val PERFORMANCE: RenderSettings = RenderSettings(
            preset = Preset.CUSTOM,
            renderScale = 0.65f,
            targetFps = 30,
            quality = Quality(
                antiAliasing = AntiAliasing.NONE,
                msaaSamples = 1,
                taa = false,
                ssao = false,
                shadows = Shadows.OFF,
                dithering = false,
                hdrColorBuffer = Level.LOW,
                postProcessing = true,
                bloomOptions = Bloom(resolution = 128, levels = 5, quality = Level.LOW, lensFlare = false),
            ),
        )

        /** 0.5 render scale, 20 fps, the [PERFORMANCE] pipeline with bloom off. */
        public val BATTERY_SAVER: RenderSettings = PERFORMANCE.copy(
            renderScale = 0.5f,
            targetFps = 20,
            quality = PERFORMANCE.quality.copy(bloom = false),
        )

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
