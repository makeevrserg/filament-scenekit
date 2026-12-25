package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPop
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds

private val POP_DURATION = 600.milliseconds

internal fun MeadowPop.isAnimating(): Boolean = progress < 1f

internal fun MeadowPop.advance(step: Duration): MeadowPop {
    val next = progress + computeProgress(step, POP_DURATION)
    return copy(progress = next.coerceAtMost(1f))
}
