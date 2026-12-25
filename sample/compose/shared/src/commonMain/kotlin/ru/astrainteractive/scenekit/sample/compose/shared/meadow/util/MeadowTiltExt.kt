package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTilt
import kotlin.math.PI
import kotlin.math.asin

private const val HALF_TURN_DEGREES = 180f
private const val DEAD_ZONE_DEGREES = 0.3f
private const val STRONG_TILT_DEGREES = 12f
private const val STRONG_TILT_SHARE = 0.7f

private fun computeTiltShare(lean: Float): Float {
    val degrees = asin(lean.coerceIn(-1f, 1f)) * HALF_TURN_DEGREES / PI.toFloat()
    val excess = degrees - degrees.coerceIn(-DEAD_ZONE_DEGREES, DEAD_ZONE_DEGREES)
    val share = excess / (STRONG_TILT_DEGREES - DEAD_ZONE_DEGREES) * STRONG_TILT_SHARE
    return share.coerceIn(-1f, 1f)
}

internal fun MeadowTilt.computeCameraOffset(): Offset {
    return Offset(x = computeTiltShare(lean.x) * CAMERA_LIMIT_X, y = computeTiltShare(lean.y) * CAMERA_LIMIT_Y)
}
