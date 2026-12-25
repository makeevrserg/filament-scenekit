package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import kotlin.time.Duration

internal data class MeadowCloud(
    val position: MeadowPoint,
    val proportion: Float,
    val grown: Duration,
    val order: Int,
    val phase: MeadowCloudPhase,
    val departing: MeadowPuff?
)
