package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFMaterialInstance
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.core.material.model.MaterialParams
import ru.astrainteractive.scenekit.core.material.model.UniformSpec

internal class MaterialState(val params: MaterialParams) {
    val specs: Map<String, UniformSpec> = params.uniforms.associateBy(UniformSpec::name)
    val values: MutableMap<String, FloatArray> = params.uniforms.associateByTo(
        HashMap(),
        UniformSpec::name,
        UniformSpec::initial,
    )
    val uniforms: MutableMap<String, MaterialUniform> = HashMap()
    val instances: MutableList<CPointer<SKFMaterialInstance>> = ArrayList()
}
