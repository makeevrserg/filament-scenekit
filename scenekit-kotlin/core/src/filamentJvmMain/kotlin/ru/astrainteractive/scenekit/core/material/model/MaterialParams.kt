package ru.astrainteractive.scenekit.core.material.model

internal data class MaterialParams(
    val id: MaterialId,
    val uniforms: List<UniformSpec>,
    val samplers: List<SamplerSpec>,
    val paths: Map<String, String>,
    val blending: String,
    val shaders: Map<String, String>,
    val shaderKeys: Map<String, String>,
)
