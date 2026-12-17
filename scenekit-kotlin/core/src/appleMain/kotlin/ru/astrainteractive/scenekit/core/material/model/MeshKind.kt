package ru.astrainteractive.scenekit.core.material.model

internal enum class MeshKind(val shaderKinds: List<String>) {
    IMPORTED(listOf("mesh", "generated")),
    GENERATED(listOf("generated")),
}
