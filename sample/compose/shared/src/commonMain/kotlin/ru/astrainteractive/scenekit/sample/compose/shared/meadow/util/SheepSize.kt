package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

private const val NEAR_DEPTH = 16f
private const val NEAR_SIZE = 0.88f
private const val MIDDLE_DEPTH = 25f
private const val MIDDLE_SIZE = 1f
private const val FAR_DEPTH = 45f
private const val FAR_SIZE = 1.36f

internal fun computeSheepSize(depth: Float): Float {
    val clamped = depth.coerceIn(NEAR_DEPTH, FAR_DEPTH)
    if (clamped < MIDDLE_DEPTH) {
        val progress = (clamped - NEAR_DEPTH) / (MIDDLE_DEPTH - NEAR_DEPTH)
        return NEAR_SIZE + (MIDDLE_SIZE - NEAR_SIZE) * progress
    }
    val progress = (clamped - MIDDLE_DEPTH) / (FAR_DEPTH - MIDDLE_DEPTH)
    return MIDDLE_SIZE + (FAR_SIZE - MIDDLE_SIZE) * progress
}
