package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import kotlin.time.Duration

internal sealed interface MeadowSheepPhase {
    data object Hidden : MeadowSheepPhase

    data object Standing : MeadowSheepPhase

    data class Growing(val elapsed: Duration) : MeadowSheepPhase

    data class Held(
        val elapsed: Duration,
        val startFat: Float
    ) : MeadowSheepPhase

    data class Settling(
        val elapsed: Duration,
        val startFat: Float
    ) : MeadowSheepPhase

    data class Vanishing(
        val elapsed: Duration,
        val duration: Duration,
        val startFat: Float,
        val startScale: Float
    ) : MeadowSheepPhase
}
