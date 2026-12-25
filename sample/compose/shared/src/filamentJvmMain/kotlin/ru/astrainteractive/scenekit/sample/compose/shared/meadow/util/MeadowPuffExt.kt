package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPuff
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds

private val SHRINK_DURATION = 120.milliseconds

internal fun MeadowPuff.computeSize(): Float = size * (1f - computeProgress(elapsed, SHRINK_DURATION))

internal fun MeadowPuff.advance(step: Duration): MeadowPuff? {
    return copy(elapsed = elapsed + step).takeIf { puff -> puff.elapsed < SHRINK_DURATION }
}
