package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.material.model.UniformSpec

internal class MaterialUniform(
    val state: MaterialState,
    val spec: UniformSpec,
) {
    var stored: FloatArray = state.values.getValue(spec.name)
        private set

    fun update(value: FloatArray): Boolean {
        if (stored.contentEquals(value)) return false
        if (stored.size == value.size) {
            value.copyInto(stored)
        } else {
            val copy = value.copyOf()
            stored = copy
            state.values[spec.name] = copy
        }
        return true
    }
}
