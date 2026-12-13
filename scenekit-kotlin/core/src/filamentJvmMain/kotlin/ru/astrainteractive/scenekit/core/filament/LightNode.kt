package ru.astrainteractive.scenekit.core.filament

import sceneapi.v1.LightDesc

internal class LightNode(
    val node: Int,
    val entity: Int,
    val light: LightDesc,
    initialIntensity: Float,
) {
    var intensity: Float = initialIntensity
        private set
    var isInScene: Boolean = false
        private set
    var innerCone: Float = light.inner_cone
        private set
    var outerCone: Float = light.outer_cone
        private set

    fun updateInScene(shown: Boolean) {
        isInScene = shown
    }

    fun updateIntensity(value: Float) {
        intensity = value
    }

    fun updateCone(inner: Float, outer: Float) {
        innerCone = inner
        outerCone = outer
    }
}
