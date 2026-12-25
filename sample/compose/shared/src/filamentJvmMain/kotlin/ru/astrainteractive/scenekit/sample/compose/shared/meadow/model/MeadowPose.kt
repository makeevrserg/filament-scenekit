package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import kotlin.time.Duration

internal data class MeadowPose(
    val right: MeadowPoint,
    val up: MeadowPoint,
    val normal: MeadowPoint,
    val timestamp: Duration
)
