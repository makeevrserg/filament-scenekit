package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.RenderOptions
import com.flipperdevices.scenekit.core.manifest.SceneManifest
import com.flipperdevices.scenekit.core.util.asBoolean
import com.flipperdevices.scenekit.core.util.asFloats
import com.flipperdevices.scenekit.core.util.asObject
import com.flipperdevices.scenekit.core.util.asText
import com.flipperdevices.scenekit.core.util.bool
import com.flipperdevices.scenekit.core.util.direct
import com.flipperdevices.scenekit.core.util.float
import com.google.android.filament.ColorGrading
import com.google.android.filament.IndirectLight
import com.google.android.filament.Skybox
import com.google.android.filament.Texture
import com.google.android.filament.ToneMapper
import com.google.android.filament.View
import com.google.android.filament.utils.KTX1Loader
import com.google.android.filament.utils.Utils
import kotlinx.serialization.json.JsonObject

internal class SceneLook(
    private val stage: SceneStage,
    private val manifest: SceneManifest,
    private val folder: SceneFolder,
    private val options: RenderOptions,
) : AutoCloseable {
    private val engine = stage.engine
    private val settings = manifest.renderSettings
    private var colorGrading: ColorGrading? = null
    private var indirectLight: IndirectLight? = null
    private var skybox: Skybox? = null
    private val cubemaps = mutableListOf<Texture>()
    private var saturation = 1f

    private companion object {
        const val MAX_COC = 32
        const val MAX_RINGS = 17
        const val IBL_BANDS = 3
        const val DEFAULT_IBL_INTENSITY = 30000f
        val IDENTITY_ROTATION = floatArrayOf(1f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 1f)
    }

    init {
        applyView()
        applyToneMapping()
        applyEnvironment()
    }

    fun setSaturation(value: Float) {
        if (value == saturation) return
        saturation = value
        applyToneMapping()
    }

    private fun section(name: String): JsonObject? = settings[name].asObject()

    private fun applyView() {
        val view = stage.view
        section("bloom")?.let { b ->
            view.bloomOptions = View.BloomOptions().apply {
                enabled = b.bool("enabled", false)
                strength = b.float("strength", strength)
                resolution = b.float("resolution", resolution.toFloat()).toInt()
                levels = b.float("levels", levels.toFloat()).toInt()
                threshold = b.bool("threshold", threshold)
                highlight = b.float("highlight", highlight)
                quality = quality(b["quality"].asText())
                lensFlare = b.bool("lensFlare", false)
            }
        }
        section("fog")?.let { f ->
            view.fogOptions = View.FogOptions().apply {
                enabled = f.bool("enabled", false) && !options.noFog
                distance = f.float("distance", distance)
                maximumOpacity = f.float("maximumOpacity", maximumOpacity)
                height = f.float("height", height)
                heightFalloff = f.float("heightFalloff", heightFalloff)
                density = f.float("density", density)
                color = f["color"].asFloats()?.takeIf { it.size >= 3 }?.copyOf(3) ?: color
                fogColorFromIbl = f.bool("fogColorFromIbl", false)
            }
        }
        section("vignette")?.let { v ->
            view.vignetteOptions = View.VignetteOptions().apply {
                enabled = v.bool("enabled", false)
                midPoint = v.float("midPoint", midPoint)
                roundness = v.float("roundness", roundness)
                feather = v.float("feather", feather)
                val rgb = v["color"].asFloats()
                if (rgb != null && rgb.size >= 3) color = floatArrayOf(rgb[0], rgb[1], rgb[2], 1f)
            }
        }
        section("ssao")?.let { a ->
            view.ambientOcclusionOptions = View.AmbientOcclusionOptions().apply {
                enabled = a.bool("enabled", false)
                radius = a.float("radius", radius)
                power = a.float("power", power)
                bias = a.float("bias", bias)
                intensity = a.float("intensity", intensity)
                resolution = a.float("resolution", resolution)
                quality = quality(a["quality"].asText())
            }
        }
        section("depthOfField")?.let { d ->
            view.depthOfFieldOptions = View.DepthOfFieldOptions().apply {
                enabled = d.bool("enabled", false)
                cocScale = d.float("cocScale", cocScale)
                cocAspectRatio = d.float("cocAspectRatio", cocAspectRatio)
                maxApertureDiameter = d.float("maxApertureDiameter", maxApertureDiameter)
                nativeResolution = d.bool("nativeResolution", nativeResolution)
                filter = if (d["filter"].asText().equals("NONE", ignoreCase = true)) View.DepthOfFieldOptions.Filter.NONE else View.DepthOfFieldOptions.Filter.MEDIAN
                maxForegroundCOC = minOf(d.float("maxForegroundCoc", 0f).toInt(), MAX_COC)
                maxBackgroundCOC = minOf(d.float("maxBackgroundCoc", 0f).toInt(), MAX_COC)
                foregroundRingCount = minOf(d.float("foregroundRingCount", 0f).toInt(), MAX_RINGS)
                backgroundRingCount = minOf(d.float("backgroundRingCount", 0f).toInt(), MAX_RINGS)
                fastGatherRingCount = minOf(d.float("fastGatherRingCount", 0f).toInt(), MAX_RINGS)
            }
        }
        section("screenSpaceReflections")?.let { r ->
            view.screenSpaceReflectionsOptions = View.ScreenSpaceReflectionsOptions().apply {
                enabled = r.bool("enabled", false)
                thickness = r.float("thickness", thickness)
                bias = r.float("bias", bias)
                maxDistance = r.float("maxDistance", maxDistance)
                stride = r.float("stride", stride)
            }
        }
        section("dynamicResolution")?.let { r ->
            view.dynamicResolutionOptions = View.DynamicResolutionOptions().apply {
                enabled = r.bool("enabled", false)
                minScale = r.float("minScale", minScale)
                maxScale = r.float("maxScale", maxScale)
                quality = quality(r["quality"].asText())
            }
        }
        section("vsmShadowOptions")?.let { v ->
            view.vsmShadowOptions = View.VsmShadowOptions().apply {
                anisotropy = v.float("anisotropy", anisotropy.toFloat()).toInt()
                mipmapping = v.bool("mipmapping", mipmapping)
                msaaSamples = v.float("msaaSamples", msaaSamples.toFloat()).toInt()
                highPrecision = v.bool("highPrecision", highPrecision)
                minVarianceScale = v.float("minVarianceScale", minVarianceScale)
                lightBleedReduction = v.float("lightBleedReduction", lightBleedReduction)
            }
        }
        section("softShadowOptions")?.let { o ->
            view.softShadowOptions = View.SoftShadowOptions().apply {
                penumbraScale = o.float("penumbraScale", penumbraScale)
                penumbraRatioScale = o.float("penumbraRatioScale", penumbraRatioScale)
            }
        }
        section("msaa")?.let { m ->
            view.multiSampleAntiAliasingOptions = View.MultiSampleAntiAliasingOptions().apply {
                enabled = m.bool("enabled", false)
                sampleCount = m.float("sampleCount", sampleCount.toFloat()).toInt()
            }
        }
        section("taa")?.let { t ->
            view.temporalAntiAliasingOptions = View.TemporalAntiAliasingOptions().apply {
                enabled = t.bool("enabled", false)
                feedback = t.float("feedback", feedback)
                filterWidth = t.float("filterWidth", filterWidth)
                sharpness = t.float("sharpness", sharpness)
            }
        }
        view.antiAliasing = if (settings["antiAliasing"].asText().equals("NONE", ignoreCase = true)) View.AntiAliasing.NONE else View.AntiAliasing.FXAA
        view.dithering = if (settings["dithering"].asText().equals("NONE", ignoreCase = true)) View.Dithering.NONE else View.Dithering.TEMPORAL
        view.isPostProcessingEnabled = settings.bool("postProcessing", true)
        view.isShadowingEnabled = settings.bool("shadowingEnabled", true)
        view.shadowType = when (settings["shadowType"].asText()?.uppercase()) {
            "VSM" -> View.ShadowType.VSM
            "DPCF" -> View.ShadowType.DPCF
            "PCSS" -> View.ShadowType.PCSS
            "PCF_D", "PCFD" -> View.ShadowType.PCFd
            else -> View.ShadowType.PCF
        }
    }

    private fun applyToneMapping() {
        val tone = section("toneMapping")
        val mapper = when (tone?.get("operator").asText()?.uppercase()?.replace("_", "")) {
            "ACESLEGACY" -> ToneMapper.ACESLegacy()
            "FILMIC" -> ToneMapper.Filmic()
            "LINEAR" -> ToneMapper.Linear()
            "PBRNEUTRAL" -> ToneMapper.PBRNeutral()
            "AGX" -> ToneMapper.Agx()
            "GENERIC" -> ToneMapper.Generic()
            else -> ToneMapper.ACES()
        }
        val grading = ColorGrading.Builder()
            .toneMapper(mapper)
            .exposure(tone?.float("exposure", 0f) ?: 0f)
            .saturation(saturation)
            .luminanceScaling(tone?.bool("luminanceScaling", false) ?: false)
            .gamutMapping(tone?.bool("gamutMapping", false) ?: false)
            .build(engine)
        stage.view.colorGrading = grading
        colorGrading?.let(engine::destroyColorGrading)
        colorGrading = grading
    }

    private fun applyEnvironment() {
        manifest.environments.firstOrNull { it["visible"].asBoolean() == true && it["source"].asObject()?.get("type").asText() == "color" }
            ?.let { env ->
                val rgb = env["source"].asObject()?.get("color").asFloats()
                if (rgb != null && rgb.size >= 3) stage.setClearColor(floatArrayOf(rgb[0], rgb[1], rgb[2], 1f))
            }
        manifest.environments.filter { it["source"].asObject()?.get("type").asText() == "custom" }.forEach { env ->
            val uid = env["source"].asObject()?.get("uid").asText() ?: return@forEach
            runCatching {
                Utils.init()
                if (env.bool("lights", true) && !options.noIndirectLight) loadIndirectLight(uid, env)
                if (env.bool("visible", false)) loadSkybox(uid)
            }.onFailure { println("environment $uid not loaded: ${it.message}") }
        }
    }

    private fun loadIndirectLight(uid: String, env: JsonObject) {
        val file = "assets/ibl/${uid}_ibl.ktx"
        if (!folder.exists(file)) return println("environment file missing: $file")
        val bytes = folder.bytes(file)
        val harmonics = KTX1Loader.getSphericalHarmonics(direct(bytes)) ?: return println("environment $file has no spherical harmonics")
        val cube = KTX1Loader.createTexture(engine, direct(bytes))
        cubemaps += cube
        val light = IndirectLight.Builder()
            .reflections(cube)
            .irradiance(IBL_BANDS, harmonics)
            .intensity(env.float("intensity", DEFAULT_IBL_INTENSITY) * (options.number("iblscale") ?: 1f))
            .rotation(IDENTITY_ROTATION)
            .build(engine)
        stage.scene.indirectLight = light
        indirectLight = light
    }

    private fun loadSkybox(uid: String) {
        val file = "assets/ibl/${uid}_skybox.ktx"
        if (!folder.exists(file)) return println("environment file missing: $file")
        val bundle = KTX1Loader.createSkybox(engine, direct(folder.bytes(file)))
        bundle.cubemap?.let { cubemaps += it }
        stage.scene.skybox = bundle.skybox
        skybox = bundle.skybox
    }

    private fun quality(name: String?): View.QualityLevel = when (name?.uppercase()) {
        "MEDIUM" -> View.QualityLevel.MEDIUM
        "HIGH" -> View.QualityLevel.HIGH
        "ULTRA" -> View.QualityLevel.ULTRA
        else -> View.QualityLevel.LOW
    }

    override fun close() {
        stage.scene.indirectLight = null
        stage.scene.skybox = null
        stage.view.colorGrading = null
        indirectLight?.let(engine::destroyIndirectLight)
        skybox?.let(engine::destroySkybox)
        cubemaps.forEach(engine::destroyTexture)
        colorGrading?.let(engine::destroyColorGrading)
    }
}
