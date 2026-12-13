package ru.astrainteractive.scenekit.core.filament

import sceneapi.v1.LightDesc

internal class LightNode(
    val node: Int,
    val entity: Int,
    val light: LightDesc,
    var intensity: Float,
) {
    var isInScene: Boolean = false
    var innerCone: Float = light.inner_cone
    var outerCone: Float = light.outer_cone
}
