package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.material.model.UniformSpec

internal class MaterialUniform(
    val state: MaterialState,
    val spec: UniformSpec,
) {
    var stored: FloatArray = state.values.getValue(spec.name)
}
