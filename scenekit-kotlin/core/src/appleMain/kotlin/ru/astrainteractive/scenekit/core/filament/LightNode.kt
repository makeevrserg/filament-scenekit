package ru.astrainteractive.scenekit.core.filament

import sceneapi.v1.LightDesc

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
