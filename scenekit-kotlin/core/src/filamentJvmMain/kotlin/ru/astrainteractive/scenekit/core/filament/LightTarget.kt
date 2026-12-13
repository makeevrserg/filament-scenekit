package ru.astrainteractive.scenekit.core.filament

internal class LightTarget(
    val nodes: List<LightNode>,
    val scale: Float,
) {
    var intensity: Float? = null
        private set
    var inner: Float? = null
        private set
    var outer: Float? = null
        private set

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
