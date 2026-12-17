package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFMaterialInstance
import kotlinx.cinterop.CPointer
import sceneapi.v1.LightDesc

internal class MeshNode(
    val node: Int,
    val entity: UInt,
) {
    var isInScene: Boolean = false
}

internal class LightNode(
    val node: Int,
    val entity: UInt,
    val light: LightDesc,
) {
    var isInScene: Boolean = false
    var intensity: Float = light.intensity
    var innerCone: Float = light.inner_cone
    var outerCone: Float = light.outer_cone
}

internal class Drawable(
    val part: GeometryPart,
    val materialId: String,
    val instance: CPointer<SKFMaterialInstance>,
)

internal enum class LightField {
    INTENSITY,
    INNER_CONE,
    OUTER_CONE,
}

internal class LightTarget(val nodes: List<LightNode>) {
    var intensity: Float? = null
    var inner: Float? = null
    var outer: Float? = null

    fun update(field: LightField, value: Float) {
        when (field) {
            LightField.INTENSITY -> intensity = value
            LightField.INNER_CONE -> inner = value
            LightField.OUTER_CONE -> outer = value
        }
    }
}

internal sealed interface PropertyRoute {
    data object Ignored : PropertyRoute

    data object Saturation : PropertyRoute

    data object CameraFov : PropertyRoute

    class Light(val target: LightTarget, val field: LightField) : PropertyRoute

    class MaterialOverride(val uniform: MaterialUniform) : PropertyRoute
}
