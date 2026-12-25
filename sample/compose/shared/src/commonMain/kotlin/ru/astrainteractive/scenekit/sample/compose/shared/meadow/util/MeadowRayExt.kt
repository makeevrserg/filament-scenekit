package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowRay

private const val NEAR_DEPTH = 19f
private const val MARCH_STEP = 0.5f
private const val MARCH_STEPS = 62
private const val BISECTIONS = 8

private fun MeadowRay.isUnderGround(depth: Float): Boolean {
    return eyeY + slopeY * depth <= computeGroundHeight(eyeX + slopeX * depth, depth)
}

internal fun MeadowRay.computePointAt(depth: Float): MeadowPoint {
    return MeadowPoint(
        x = eyeX + slopeX * depth,
        y = eyeY + slopeY * depth,
        z = -depth
    )
}

internal fun MeadowRay.findGroundPoint(): MeadowPoint? {
    val hitStep = (0..MARCH_STEPS).firstOrNull { step -> isUnderGround(NEAR_DEPTH + step * MARCH_STEP) } ?: return null
    if (hitStep == 0) {
        val nearest = computePointAt(NEAR_DEPTH)
        return nearest.copy(y = computeGroundHeight(nearest.x, NEAR_DEPTH))
    }
    val depth = (1..BISECTIONS).fold(NEAR_DEPTH + hitStep * MARCH_STEP) { under, step ->
        val middle = under - MARCH_STEP / (1 shl step)
        if (isUnderGround(middle)) middle else under
    }
    return computePointAt(depth)
}
