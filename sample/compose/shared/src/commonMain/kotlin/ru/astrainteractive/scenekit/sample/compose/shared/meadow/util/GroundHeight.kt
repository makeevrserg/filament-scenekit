package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import kotlin.math.exp
import kotlin.math.sin

private const val HILL_START_DEPTH = 20f
private const val HILL_LENGTH = 30f
private const val HILL_MAX = 3f
private const val HILL_HEIGHT = 3.85f
private const val HILL_TILT = 0.10f
private const val CREST_DEPTH = 45f
private const val CREST_DROP = 0.025f
private const val NEAR_DEPTH = 14f
private const val NEAR_LENGTH = 10f
private const val NEAR_HEIGHT = 1.1f
private const val MOUND_DEPTH = 7f
private const val MOUND_LENGTH = 3f
private const val MOUND_BASE = 0.10f
private const val MOUND_SLOPE = 0.16f
private const val MOUND_MIN_X = -3f
private const val MOUND_MAX_X = 4f
private const val MOUND_WAVE = 0.10f
private const val MOUND_WAVE_TURN = 1.1f
private const val MOUND_WAVE_SHIFT = 0.6f
private const val GROUND_BASE = 0.15f
private const val ROLL_HEIGHT = 0.10f
private const val ROLL_TURN_X = 0.35f
private const val ROLL_TURN_DEPTH = 0.22f

private fun computeMoundHeight(x: Float, depth: Float): Float {
    val distance = (depth - MOUND_DEPTH) / MOUND_LENGTH
    val slope = MOUND_SLOPE * x.coerceIn(MOUND_MIN_X, MOUND_MAX_X) / MOUND_MAX_X
    val wave = MOUND_WAVE * sin(MOUND_WAVE_TURN * x + MOUND_WAVE_SHIFT)
    return exp(-distance * distance) * (MOUND_BASE + slope + wave)
}

internal fun computeGroundHeight(x: Float, depth: Float): Float {
    val hillProgress = (depth - HILL_START_DEPTH) / HILL_LENGTH
    val hill = hillProgress.coerceIn(0f, HILL_MAX)
    val crest = depth.minus(CREST_DEPTH).coerceAtLeast(0f)
    val nearProgress = (NEAR_DEPTH - depth) / NEAR_LENGTH
    val near = computeSmoothProgress(nearProgress)
    val roll = nearProgress.unaryMinus().coerceIn(0f, 1f)
    val hillHeight = hill * hill * (HILL_HEIGHT - HILL_TILT * x) - CREST_DROP * crest * crest
    val rollHeight = ROLL_HEIGHT * sin(ROLL_TURN_X * x + ROLL_TURN_DEPTH * depth) * roll
    return computeMoundHeight(x, depth) + GROUND_BASE + hillHeight + NEAR_HEIGHT * near + rollHeight
}
