package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPose
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTilt
import kotlin.math.exp
import kotlin.math.sqrt
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

private const val MIN_LENGTH = 0.001f

private val NEUTRAL_DURATION = 4.seconds
private val LONGEST_GAP = 500.milliseconds

private fun MeadowPoint.dot(other: MeadowPoint): Float = x * other.x + y * other.y + z * other.z

private fun MeadowPose.buildDirection(
    alongRight: Float,
    alongUp: Float,
    alongNormal: Float
): MeadowPoint {
    return MeadowPoint(
        x = right.x * alongRight + up.x * alongUp + normal.x * alongNormal,
        y = right.y * alongRight + up.y * alongUp + normal.y * alongNormal,
        z = right.z * alongRight + up.z * alongUp + normal.z * alongNormal
    )
}

private fun MeadowPose.buildNeutral(lean: Offset): MeadowPoint {
    val rest = 1f - lean.getDistanceSquared()
    return buildDirection(
        alongRight = -lean.x,
        alongUp = -lean.y,
        alongNormal = sqrt(rest.coerceAtLeast(0f))
    )
}

private fun MeadowPoint.driftTo(target: MeadowPoint, step: Duration): MeadowPoint {
    val progress = 1f - exp(-step.div(NEUTRAL_DURATION)).toFloat()
    val drifted = MeadowPoint(
        x = x + (target.x - x) * progress,
        y = y + (target.y - y) * progress,
        z = z + (target.z - z) * progress
    )
    val length = sqrt(drifted.dot(drifted))
    if (length < MIN_LENGTH) return target
    return MeadowPoint(
        x = drifted.x / length,
        y = drifted.y / length,
        z = drifted.z / length
    )
}

internal fun trackTilt(
    previous: MeadowTilt?,
    pose: MeadowPose,
    isFrozen: Boolean
): MeadowTilt {
    if (previous == null) {
        return MeadowTilt(
            neutral = pose.normal,
            lean = Offset.Zero,
            timestamp = pose.timestamp
        )
    }
    val step = pose.timestamp - previous.timestamp
    val isContinued = !isFrozen && step in Duration.ZERO..LONGEST_GAP
    val neutral = if (isContinued) {
        previous.neutral.driftTo(pose.normal, step)
    } else {
        pose.buildNeutral(previous.lean)
    }
    return MeadowTilt(
        neutral = neutral,
        lean = Offset(x = -pose.right.dot(neutral), y = -pose.up.dot(neutral)),
        timestamp = pose.timestamp
    )
}
