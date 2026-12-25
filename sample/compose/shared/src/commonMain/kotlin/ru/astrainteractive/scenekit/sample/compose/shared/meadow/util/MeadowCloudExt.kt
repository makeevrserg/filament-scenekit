package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloud
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloudPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPuff
import kotlin.math.PI
import kotlin.math.exp
import kotlin.math.sin
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.DurationUnit

private const val FLOAT_HEIGHT = 2.2f
private const val RISE_SPEED = 3f
private const val BOB_HEIGHT = 0.12f
private const val FULL_TURN = 2f * PI.toFloat()

private val BOB_DURATION = 5.seconds
private val GROW_DURATION = 400.milliseconds
private val FALL_DURATION = 350.milliseconds
private val LANDING_SHRINK_DURATION = 150.milliseconds

private fun MeadowCloud.advanceFloating(phase: MeadowCloudPhase.Floating, step: Duration): MeadowCloud {
    val elapsed = phase.elapsed + step
    val seconds = elapsed.toDouble(DurationUnit.SECONDS).toFloat()
    val rise = (phase.startY - phase.restY) * exp(-RISE_SPEED * seconds)
    val bob = BOB_HEIGHT * sin(elapsed.div(BOB_DURATION).toFloat() * FULL_TURN)
    return copy(position = position.copy(y = phase.restY + rise + bob), phase = phase.copy(elapsed = elapsed))
}

private fun MeadowCloud.advanceFalling(phase: MeadowCloudPhase.Falling, step: Duration): MeadowCloud {
    val elapsed = phase.elapsed + step
    val progress = computeProgress(elapsed, FALL_DURATION)
    val fallen = progress * progress
    return copy(
        position = MeadowPoint(
            x = phase.from.x + (phase.to.x - phase.from.x) * fallen,
            y = phase.from.y + (phase.to.y - phase.from.y) * fallen,
            z = phase.from.z + (phase.to.z - phase.from.z) * fallen
        ),
        phase = phase.copy(elapsed = elapsed)
    )
}

private fun MeadowCloud.advanceVanishing(phase: MeadowCloudPhase.Vanishing, step: Duration): MeadowCloud {
    val elapsed = phase.elapsed + step
    val isGone = elapsed >= LANDING_SHRINK_DURATION
    return copy(phase = if (isGone) MeadowCloudPhase.Hidden else phase.copy(elapsed = elapsed))
}

internal fun MeadowCloud.isTouchable(): Boolean {
    return phase is MeadowCloudPhase.Floating || phase is MeadowCloudPhase.Falling
}

internal fun MeadowCloud.findFinishedFall(): MeadowCloudPhase.Falling? {
    val falling = phase as? MeadowCloudPhase.Falling
    return falling?.takeIf { fall -> fall.elapsed >= FALL_DURATION }
}

internal fun MeadowCloud.computeSheepSizeAt(depth: Float): Float = proportion * computeSheepSize(depth)

internal fun MeadowCloud.computeSize(): Float {
    val growth = computeOvershootProgress(computeProgress(grown, GROW_DURATION))
    val size = computeSheepSizeAt(-position.z) * growth
    return when (phase) {
        MeadowCloudPhase.Hidden -> 0f
        MeadowCloudPhase.Held, is MeadowCloudPhase.Floating, is MeadowCloudPhase.Falling -> size
        is MeadowCloudPhase.Vanishing -> size * (1f - computeProgress(phase.elapsed, LANDING_SHRINK_DURATION))
    }
}

internal fun MeadowCloud.buildPuff(): MeadowPuff? {
    if (phase is MeadowCloudPhase.Hidden) return null
    return MeadowPuff(
        position = position,
        size = computeSize(),
        elapsed = Duration.ZERO
    )
}

internal fun MeadowCloud.release(): MeadowCloud {
    val lowestRest = computeGroundHeight(position.x, -position.z) + FLOAT_HEIGHT
    return copy(
        phase = MeadowCloudPhase.Floating(
            elapsed = Duration.ZERO,
            startY = position.y,
            restY = position.y.coerceAtLeast(lowestRest)
        )
    )
}

internal fun MeadowCloud.advance(step: Duration): MeadowCloud {
    if (departing != null) return copy(departing = departing.advance(step))
    val aged = copy(grown = grown.plus(step).coerceAtMost(GROW_DURATION))
    return when (phase) {
        MeadowCloudPhase.Hidden -> this
        MeadowCloudPhase.Held -> aged
        is MeadowCloudPhase.Floating -> aged.advanceFloating(phase, step)
        is MeadowCloudPhase.Falling -> aged.advanceFalling(phase, step)
        is MeadowCloudPhase.Vanishing -> aged.advanceVanishing(phase, step)
    }
}
