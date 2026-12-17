package ru.astrainteractive.scenekit.core.material.model

internal data class SamplerSpec(
    val name: String,
    val type: String,
    val srgb: Boolean,
    val width: Int,
    val height: Int,
    val textures: List<Int>,
)
