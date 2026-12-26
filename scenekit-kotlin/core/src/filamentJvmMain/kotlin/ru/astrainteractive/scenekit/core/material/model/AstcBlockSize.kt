package ru.astrainteractive.scenekit.core.material.model

internal enum class AstcBlockSize(val edge: Int, val label: String) {
    B4X4(edge = 4, label = "4x4"),
    B6X6(edge = 6, label = "6x6"),
    B8X8(edge = 8, label = "8x8"),
}
