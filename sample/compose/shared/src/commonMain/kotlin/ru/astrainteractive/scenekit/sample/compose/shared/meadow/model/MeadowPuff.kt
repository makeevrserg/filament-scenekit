package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import kotlin.time.Duration

internal data class MeadowPuff(
    val position: MeadowPoint,
    val size: Float,
    val elapsed: Duration
)
