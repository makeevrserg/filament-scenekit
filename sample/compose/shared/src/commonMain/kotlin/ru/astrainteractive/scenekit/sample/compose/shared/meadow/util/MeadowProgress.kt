package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import kotlin.time.Duration

private const val SMOOTH_FACTOR = 3f
private const val OVERSHOOT = 1.2f

internal fun computeProgress(elapsed: Duration, duration: Duration): Float {
    return elapsed.div(duration).toFloat().coerceIn(0f, 1f)
}

internal fun computeSmoothProgress(progress: Float): Float {
    val clamped = progress.coerceIn(0f, 1f)
    return clamped * clamped * (SMOOTH_FACTOR - 2f * clamped)
}

internal fun computeOvershootProgress(progress: Float): Float {
    val remaining = progress.coerceIn(0f, 1f) - 1f
    return 1f + remaining * remaining * ((OVERSHOOT + 1f) * remaining + OVERSHOOT)
}
