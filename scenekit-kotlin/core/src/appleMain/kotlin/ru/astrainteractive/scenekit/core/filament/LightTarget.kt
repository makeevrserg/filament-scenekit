package ru.astrainteractive.scenekit.core.filament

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
