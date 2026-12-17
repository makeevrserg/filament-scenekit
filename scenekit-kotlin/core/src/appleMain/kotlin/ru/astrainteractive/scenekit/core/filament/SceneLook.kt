package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFStage
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.cValue
import kotlinx.cinterop.refTo
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.util.writeView
import ru.astrainteractive.scenekit.filamentapple.SKFViewDesc
import ru.astrainteractive.scenekit.filamentapple.skf_stage_apply_view
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_clear_color
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_color_grading
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_indirect_light
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_shadowing
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_skybox
import sceneapi.v1.EnvironmentDesc
import sceneapi.v1.IblDesc
import sceneapi.v1.ViewDesc

internal class SceneLook(
    private val stage: CPointer<SKFStage>,
    private val view: ViewDesc?,
    private val folder: SceneFolder,
) {
    private var saturation: Float = 1f

    private fun applyToneMapping() {
        val toneMapping = view?.tone_mapping
        skf_stage_set_color_grading(
            stage,
            toneMapping?.tone_mapper?.value ?: 0,
            toneMapping?.exposure ?: 0f,
            saturation,
            toneMapping?.luminance_scaling ?: false,
            toneMapping?.gamut_mapping ?: false,
        )
    }

    private fun loadIndirectLight(ibl: IblDesc) {
        val file = "assets/ibl/${ibl.uid}_ibl.ktx"
        val bytes = folder.readOrNull(file) { readByteArray() }
        if (bytes == null || bytes.isEmpty()) {
            logScene("environment file missing: $file")
            return
        }
        val hasHarmonics = skf_stage_set_indirect_light(
            stage,
            bytes.refTo(0),
            bytes.size.toULong(),
            ibl.intensity,
        )
        if (!hasHarmonics) logScene("environment $file has no spherical harmonics")
    }

    private fun loadSkybox(uid: String) {
        val file = "assets/ibl/${uid}_skybox.ktx"
        val bytes = folder.readOrNull(file) { readByteArray() }
        if (bytes == null || bytes.isEmpty()) {
            logScene("environment file missing: $file")
            return
        }
        skf_stage_set_skybox(
            stage,
            bytes.refTo(0),
            bytes.size.toULong(),
        )
    }

    fun apply(environment: EnvironmentDesc?, castsShadows: Boolean) {
        if (view != null) skf_stage_apply_view(stage, cValue<SKFViewDesc> { writeView(view) })
        if (!castsShadows) skf_stage_set_shadowing(stage, false)
        applyToneMapping()
        if (environment == null) return
        environment.clear_color?.let { color ->
            skf_stage_set_clear_color(
                stage,
                color.r,
                color.g,
                color.b,
                1f,
            )
        }
        environment.ibl.forEach { ibl ->
            if (ibl.lights) loadIndirectLight(ibl)
            if (ibl.visible) loadSkybox(ibl.uid)
        }
    }

    fun updateSaturation(value: Float) {
        if (value == saturation) return
        saturation = value
        applyToneMapping()
    }

    fun interface Factory {
        operator fun invoke(
            stage: CPointer<SKFStage>,
            view: ViewDesc?,
            folder: SceneFolder,
        ): SceneLook
    }
}
