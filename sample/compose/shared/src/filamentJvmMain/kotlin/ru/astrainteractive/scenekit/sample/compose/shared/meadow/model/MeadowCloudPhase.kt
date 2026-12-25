package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import kotlin.time.Duration

internal sealed interface MeadowCloudPhase {
    data object Hidden : MeadowCloudPhase

    data object Held : MeadowCloudPhase

    data class Floating(
        val elapsed: Duration,
        val startY: Float,
        val restY: Float
    ) : MeadowCloudPhase

    data class Falling(
        val elapsed: Duration,
        val from: MeadowPoint,
        val to: MeadowPoint,
        val sheepSlot: Int,
        val sheepYaw: Float
    ) : MeadowCloudPhase

    data class Vanishing(val elapsed: Duration) : MeadowCloudPhase
}
