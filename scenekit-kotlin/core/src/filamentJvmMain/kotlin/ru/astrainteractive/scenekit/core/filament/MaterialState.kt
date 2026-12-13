package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.MaterialInstance
import ru.astrainteractive.scenekit.core.material.model.MaterialParams
import ru.astrainteractive.scenekit.core.material.model.UniformSpec

internal class MaterialState(val params: MaterialParams) {
    val specs: Map<String, UniformSpec> = params.uniforms.associateBy(UniformSpec::name)
    val values: MutableMap<String, FloatArray> = buildMap {
        params.uniforms.forEach { spec -> put(spec.name, spec.default.copyOf()) }
    }.toMutableMap()
    val uniforms: HashMap<String, MaterialUniform> = HashMap()
    val instances: MutableList<MaterialInstance> = mutableListOf()
}
