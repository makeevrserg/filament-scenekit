package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.ColorGrading
import com.google.android.filament.IndirectLight
import com.google.android.filament.Skybox
import com.google.android.filament.ToneMapper
import com.google.android.filament.utils.KTX1Loader
import com.google.android.filament.utils.Utils
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.findNumber
import ru.astrainteractive.scenekit.core.manifest.util.isIndirectLightDisabled
import ru.astrainteractive.scenekit.core.model.SceneEnvironmentError
import ru.astrainteractive.scenekit.core.util.toDirectByteBuffer
import ru.astrainteractive.scenekit.core.util.toOpaqueRgba
import sceneapi.v1.EnvironmentDesc
import sceneapi.v1.IblDesc
import sceneapi.v1.ToneMapperOperator
import sceneapi.v1.ToneMappingDesc
import sceneapi.v1.ViewDesc
import java.io.IOException

internal class SceneLook(
    private val stage: SceneStage,
    viewDesc: ViewDesc?,
    environment: EnvironmentDesc?,
    castsShadows: Boolean,
    hasRefraction: Boolean,
    private val folder: SceneFolder,
    preloadedEnvironment: Map<String, PreloadedCubemap>,
    private val options: RenderOptions,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val engine = stage.engine
    private val toneMapping: ToneMappingDesc? = viewDesc?.tone_mapping
    private var colorGrading: ColorGrading? = null
    private var indirectLight: IndirectLight? = null
    private var skybox: Skybox? = null
    private var saturation = 1f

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

    private fun loadIndirectLight(
        ibl: IblDesc,
        preloadedEnvironment: Map<String, PreloadedCubemap>,
    ) {
        val file = "assets/ibl/${ibl.uid}_ibl.ktx"
        val preloaded = preloadedEnvironment[file]
        val fallbackBytes = if (preloaded == null) {
            if (!folder.exists(file)) {
                logger.warn(LOG_TAG, "environment file missing: $file")
                return
            }
            folder.readBytes(file)
        } else {
            null
        }
        val buffer = preloaded?.buffer ?: fallbackBytes?.toDirectByteBuffer() ?: return
        val harmonics = KTX1Loader.getSphericalHarmonics(buffer.duplicate())
        if (harmonics == null) {
            logger.warn(LOG_TAG, "environment $file has no spherical harmonics")
            return
        }
        val cube = if (preloaded != null) {
            stage.sceneEngine.resolveCubemap(preloaded.hash, preloaded.buffer)
        } else {
            stage.sceneEngine.resolveCubemap(fallbackBytes ?: return)
        }
        val light = IndirectLight.Builder()
            .reflections(cube)
            .irradiance(IBL_BANDS, harmonics)
            .intensity(ibl.intensity * (options.findNumber("iblscale") ?: 1f))
            .rotation(IDENTITY_ROTATION)
            .build(engine)
        stage.scene.indirectLight = light
        indirectLight = light
    }

    private fun loadSkybox(
        uid: String,
        preloadedEnvironment: Map<String, PreloadedCubemap>,
    ) {
        val file = "assets/ibl/${uid}_skybox.ktx"
        val preloaded = preloadedEnvironment[file]
        val cube = if (preloaded != null) {
            stage.sceneEngine.resolveCubemap(preloaded.hash, preloaded.buffer)
        } else {
            if (!folder.exists(file)) {
                logger.warn(LOG_TAG, "environment file missing: $file")
                return
            }
            stage.sceneEngine.resolveCubemap(folder.readBytes(file))
        }
        val built = Skybox.Builder()
            .environment(cube)
            .showSun(true)
            .build(engine)
        stage.scene.skybox = built
        skybox = built
    }

    private fun applyEnvironment(
        environment: EnvironmentDesc,
        preloadedEnvironment: Map<String, PreloadedCubemap>,
    ) {
        environment.clear_color?.let { rgb -> stage.setClearColor(rgb.toOpaqueRgba()) }
        environment.ibl.forEach { ibl ->
            runCatching {
                Utils.init()
                if (ibl.lights && !options.isIndirectLightDisabled) loadIndirectLight(ibl, preloadedEnvironment)
                if (ibl.visible) loadSkybox(ibl.uid, preloadedEnvironment)
            }.onFailure { t ->
                val error = when (t) {
                    is IOException -> SceneEnvironmentError("Failed to read environment ${ibl.uid}", t)
                    is IllegalStateException -> SceneEnvironmentError("Failed to build environment ${ibl.uid}", t)
                    else -> SceneEnvironmentError("Environment ${ibl.uid} not loaded", t)
                }
                logger.warn(LOG_TAG, error.message.orEmpty(), error)
            }
        }
    }

    fun setSaturation(value: Float) {
        if (value == saturation) return
        saturation = value
        applyToneMapping()
    }

    override fun close() {
        stage.scene.indirectLight = null
        stage.scene.skybox = null
        stage.view.colorGrading = null
        indirectLight?.let(engine::destroyIndirectLight)
        skybox?.let(engine::destroySkybox)
        colorGrading?.let(engine::destroyColorGrading)
    }

    init {
        try {
            viewDesc?.let { desc -> stage.view.applyViewDesc(desc, options) }
            if (!castsShadows) stage.view.isShadowingEnabled = false
            stage.view.setScreenSpaceRefractionEnabled(hasRefraction)
            applyToneMapping()
            environment?.let { desc -> applyEnvironment(desc, preloadedEnvironment) }
        } catch (t: Throwable) {
            close()
            throw t
        }
    }

    private companion object {
        const val LOG_TAG = "SceneKitLook"
        const val IBL_BANDS = 3
        val IDENTITY_ROTATION = floatArrayOf(
            1f,
            0f,
            0f,
            0f,
            1f,
            0f,
            0f,
            0f,
            1f,
        )
    }
}
