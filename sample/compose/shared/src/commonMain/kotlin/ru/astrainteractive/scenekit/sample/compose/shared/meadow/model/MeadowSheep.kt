package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

internal data class MeadowSheep(
    val x: Float,
    val depth: Float,
    val yaw: Float,
    val size: Float,
    val order: Int,
    val phase: MeadowSheepPhase
)
