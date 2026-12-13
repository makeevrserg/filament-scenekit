package ru.astrainteractive.scenekit.core.filament

internal class LightTarget(
    val nodes: List<LightNode>,
    val scale: Float,
) {
    var intensity: Float? = null
    var inner: Float? = null
    var outer: Float? = null

    fun updateField(field: LightField, value: Float) {
        when (field) {
            LightField.INTENSITY -> intensity = value
            LightField.INNER_CONE -> inner = value
            LightField.OUTER_CONE -> outer = value
        }
    }

    fun clearPending() {
        intensity = null
        inner = null
        outer = null
    }
}
