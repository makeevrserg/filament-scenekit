package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.RenderOptions
import com.flipperdevices.scenekit.core.util.direct
import com.google.android.filament.ColorGrading
import com.google.android.filament.IndirectLight
import com.google.android.filament.Skybox
import com.google.android.filament.ToneMapper
import com.google.android.filament.View
import com.google.android.filament.utils.KTX1Loader
import com.google.android.filament.utils.Utils
import sceneapi.v1.AntiAliasing
import sceneapi.v1.DepthOfFieldFilter
import sceneapi.v1.Dithering
import sceneapi.v1.EnvironmentDesc
import sceneapi.v1.IblDesc
import sceneapi.v1.QualityLevel
import sceneapi.v1.Rgb
import sceneapi.v1.ShadowType
import sceneapi.v1.ToneMapperOperator
import sceneapi.v1.ToneMappingDesc
import sceneapi.v1.ViewDesc

internal class SceneLook(
    private val stage: SceneStage,
    viewDesc: ViewDesc?,
    environment: EnvironmentDesc?,
    castsShadows: Boolean,
    private val folder: SceneFolder,
    private val options: RenderOptions,
) : AutoCloseable {
    private val engine = stage.engine
    private val toneMapping: ToneMappingDesc? = viewDesc?.tone_mapping
    private var colorGrading: ColorGrading? = null
    private var indirectLight: IndirectLight? = null
    private var skybox: Skybox? = null
    private var saturation = 1f

    private companion object {
        const val MAX_COC = 32
        const val MAX_RINGS = 17
        const val IBL_BANDS = 3
        val IDENTITY_ROTATION = floatArrayOf(1f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 1f)
    }

    init {
        viewDesc?.let(::applyView)
        if (!castsShadows) stage.view.isShadowingEnabled = false
        applyToneMapping()
        environment?.let(::applyEnvironment)
    }

    fun setSaturation(value: Float) {
        if (value == saturation) return
        saturation = value
        applyToneMapping()
    }

    private fun applyView(desc: ViewDesc) {
        val view = stage.view
        desc.bloom?.let { b ->
            view.bloomOptions = View.BloomOptions().apply {
                enabled = b.enabled
                strength = b.strength ?: strength
                resolution = b.resolution ?: resolution
                levels = b.levels ?: levels
                threshold = b.threshold ?: threshold
                highlight = b.highlight ?: highlight
                quality = selectQuality(b.quality)
                lensFlare = b.lens_flare
            }
        }
        desc.fog?.let { f ->
            view.fogOptions = View.FogOptions().apply {
                enabled = f.enabled && !options.noFog
                distance = f.distance ?: distance
                maximumOpacity = f.maximum_opacity ?: maximumOpacity
                height = f.height ?: height
                heightFalloff = f.height_falloff ?: heightFalloff
                density = f.density ?: density
                color = f.color?.let { rgb -> floatArrayOf(rgb.r, rgb.g, rgb.b) } ?: color
                fogColorFromIbl = f.fog_color_from_ibl
            }
        }
        desc.vignette?.let { v ->
            view.vignetteOptions = View.VignetteOptions().apply {
                enabled = v.enabled
                midPoint = v.mid_point ?: midPoint
                roundness = v.roundness ?: roundness
                feather = v.feather ?: feather
                v.color?.let { rgb -> color = rgb.toOpaque() }
            }
        }
        desc.ssao?.let { a ->
            view.ambientOcclusionOptions = View.AmbientOcclusionOptions().apply {
                enabled = a.enabled
                radius = a.radius ?: radius
                power = a.power ?: power
                bias = a.bias ?: bias
                intensity = a.intensity ?: intensity
                resolution = a.resolution ?: resolution
                quality = selectQuality(a.quality)
            }
        }
        desc.depth_of_field?.let { d ->
            view.depthOfFieldOptions = View.DepthOfFieldOptions().apply {
                enabled = d.enabled
                cocScale = d.coc_scale ?: cocScale
                cocAspectRatio = d.coc_aspect_ratio ?: cocAspectRatio
                maxApertureDiameter = d.max_aperture_diameter ?: maxApertureDiameter
                nativeResolution = d.native_resolution ?: nativeResolution
                filter = if (d.filter == DepthOfFieldFilter.DEPTH_OF_FIELD_FILTER_NONE) View.DepthOfFieldOptions.Filter.NONE else View.DepthOfFieldOptions.Filter.MEDIAN
                maxForegroundCOC = minOf(d.max_foreground_coc, MAX_COC)
                maxBackgroundCOC = minOf(d.max_background_coc, MAX_COC)
                foregroundRingCount = minOf(d.foreground_ring_count, MAX_RINGS)
                backgroundRingCount = minOf(d.background_ring_count, MAX_RINGS)
                fastGatherRingCount = minOf(d.fast_gather_ring_count, MAX_RINGS)
            }
        }
        desc.screen_space_reflections?.let { r ->
            view.screenSpaceReflectionsOptions = View.ScreenSpaceReflectionsOptions().apply {
                enabled = r.enabled
                thickness = r.thickness ?: thickness
                bias = r.bias ?: bias
                maxDistance = r.max_distance ?: maxDistance
                stride = r.stride ?: stride
            }
        }
        desc.dynamic_resolution?.let { r ->
            view.dynamicResolutionOptions = View.DynamicResolutionOptions().apply {
                enabled = r.enabled
                minScale = r.min_scale ?: minScale
                maxScale = r.max_scale ?: maxScale
                quality = selectQuality(r.quality)
            }
        }
        desc.vsm_shadow?.let { v ->
            view.vsmShadowOptions = View.VsmShadowOptions().apply {
                anisotropy = v.anisotropy ?: anisotropy
                mipmapping = v.mipmapping ?: mipmapping
                msaaSamples = v.msaa_samples ?: msaaSamples
                highPrecision = v.high_precision ?: highPrecision
                minVarianceScale = v.min_variance_scale ?: minVarianceScale
                lightBleedReduction = v.light_bleed_reduction ?: lightBleedReduction
            }
        }
        desc.soft_shadow?.let { o ->
            view.softShadowOptions = View.SoftShadowOptions().apply {
                penumbraScale = o.penumbra_scale ?: penumbraScale
                penumbraRatioScale = o.penumbra_ratio_scale ?: penumbraRatioScale
            }
        }
        desc.msaa?.let { m ->
            view.multiSampleAntiAliasingOptions = View.MultiSampleAntiAliasingOptions().apply {
                enabled = m.enabled
                sampleCount = m.sample_count ?: sampleCount
            }
        }
        desc.taa?.let { t ->
            view.temporalAntiAliasingOptions = View.TemporalAntiAliasingOptions().apply {
                enabled = t.enabled
                feedback = t.feedback ?: feedback
                filterWidth = t.filter_width ?: filterWidth
                sharpness = t.sharpness ?: sharpness
            }
        }
        view.antiAliasing = if (desc.anti_aliasing == AntiAliasing.ANTI_ALIASING_NONE) View.AntiAliasing.NONE else View.AntiAliasing.FXAA
        view.dithering = if (desc.dithering == Dithering.DITHERING_NONE) View.Dithering.NONE else View.Dithering.TEMPORAL
        view.isPostProcessingEnabled = desc.post_processing
        view.isShadowingEnabled = desc.shadowing_enabled
        view.shadowType = when (desc.shadow_type) {
            ShadowType.SHADOW_TYPE_PCF -> View.ShadowType.PCF
            ShadowType.SHADOW_TYPE_VSM -> View.ShadowType.VSM
            ShadowType.SHADOW_TYPE_DPCF -> View.ShadowType.DPCF
            ShadowType.SHADOW_TYPE_PCSS -> View.ShadowType.PCSS
            ShadowType.SHADOW_TYPE_PCFD -> View.ShadowType.PCFd
        }
    }

    private fun applyToneMapping() {
        val tone = toneMapping
        val mapper = when (tone?.tone_mapper) {
            null, ToneMapperOperator.TONE_MAPPER_OPERATOR_ACES -> ToneMapper.ACES()
            ToneMapperOperator.TONE_MAPPER_OPERATOR_ACES_LEGACY -> ToneMapper.ACESLegacy()
            ToneMapperOperator.TONE_MAPPER_OPERATOR_FILMIC -> ToneMapper.Filmic()
            ToneMapperOperator.TONE_MAPPER_OPERATOR_LINEAR -> ToneMapper.Linear()
            ToneMapperOperator.TONE_MAPPER_OPERATOR_PBR_NEUTRAL -> ToneMapper.PBRNeutral()
            ToneMapperOperator.TONE_MAPPER_OPERATOR_AGX -> ToneMapper.Agx()
            ToneMapperOperator.TONE_MAPPER_OPERATOR_GENERIC -> ToneMapper.Generic()
        }
        val grading = ColorGrading.Builder()
            .toneMapper(mapper)
            .exposure(tone?.exposure ?: 0f)
            .saturation(saturation)
            .luminanceScaling(tone?.luminance_scaling ?: false)
            .gamutMapping(tone?.gamut_mapping ?: false)
            .build(engine)
        stage.view.colorGrading = grading
        colorGrading?.let(engine::destroyColorGrading)
        colorGrading = grading
    }

    private fun applyEnvironment(environment: EnvironmentDesc) {
        environment.clear_color?.let { rgb -> stage.setClearColor(rgb.toOpaque()) }
        environment.ibl.forEach { ibl ->
            runCatching {
                Utils.init()
                if (ibl.lights && !options.noIndirectLight) loadIndirectLight(ibl)
                if (ibl.visible) loadSkybox(ibl.uid)
            }.onFailure { println("environment ${ibl.uid} not loaded: ${it.message}") }
        }
    }

    private fun loadIndirectLight(ibl: IblDesc) {
        val file = "assets/ibl/${ibl.uid}_ibl.ktx"
        if (!folder.exists(file)) return println("environment file missing: $file")
        val bytes = folder.bytes(file)
        val harmonics = KTX1Loader.getSphericalHarmonics(direct(bytes)) ?: return println("environment $file has no spherical harmonics")
        val cube = stage.sceneEngine.resolveCubemap(bytes)
        val light = IndirectLight.Builder()
            .reflections(cube)
            .irradiance(IBL_BANDS, harmonics)
            .intensity(ibl.intensity * (options.number("iblscale") ?: 1f))
            .rotation(IDENTITY_ROTATION)
            .build(engine)
        stage.scene.indirectLight = light
        indirectLight = light
    }

    private fun loadSkybox(uid: String) {
        val file = "assets/ibl/${uid}_skybox.ktx"
        if (!folder.exists(file)) return println("environment file missing: $file")
        val cube = stage.sceneEngine.resolveCubemap(folder.bytes(file))
        val built = Skybox.Builder().environment(cube).showSun(true).build(engine)
        stage.scene.skybox = built
        skybox = built
    }

    private fun selectQuality(level: QualityLevel): View.QualityLevel = when (level) {
        QualityLevel.QUALITY_LEVEL_LOW -> View.QualityLevel.LOW
        QualityLevel.QUALITY_LEVEL_MEDIUM -> View.QualityLevel.MEDIUM
        QualityLevel.QUALITY_LEVEL_HIGH -> View.QualityLevel.HIGH
        QualityLevel.QUALITY_LEVEL_ULTRA -> View.QualityLevel.ULTRA
    }

    private fun Rgb.toOpaque(): FloatArray = floatArrayOf(r, g, b, 1f)

    override fun close() {
        stage.scene.indirectLight = null
        stage.scene.skybox = null
        stage.view.colorGrading = null
        indirectLight?.let(engine::destroyIndirectLight)
        skybox?.let(engine::destroySkybox)
        colorGrading?.let(engine::destroyColorGrading)
    }
}
