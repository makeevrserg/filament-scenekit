package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheepPhase
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.sin
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.DurationUnit

private const val FULL_FAT = 1.32f
private const val WOBBLE_START = 2f / 3f
private const val WOBBLE_FAT = 0.03f
private const val WOBBLE_TURNS = 9f
private const val SPRING_DAMPING = 10f
private const val SPRING_SPEED = 22f
private const val FULL_TURN = 2f * PI.toFloat()

private val HOLD_DELAY = 120.milliseconds
private val FATTEN_DURATION = 550.milliseconds
private val POP_DELAY = 700.milliseconds
private val SETTLE_DURATION = 500.milliseconds
private val GROW_DURATION = 450.milliseconds

private fun MeadowSheepPhase.Held.computeHeldFat(): Float {
    val progress = computeProgress(elapsed - HOLD_DELAY, FATTEN_DURATION)
    val wobbleProgress = (progress - WOBBLE_START) / (1f - WOBBLE_START)
    val wobble = wobbleProgress.coerceAtLeast(0f) * sin(progress * WOBBLE_TURNS * FULL_TURN)
    return startFat + (FULL_FAT - startFat) * computeSmoothProgress(progress) + WOBBLE_FAT * wobble
}

private fun MeadowSheepPhase.Settling.computeSettlingFat(): Float {
    val seconds = elapsed.toDouble(DurationUnit.SECONDS).toFloat()
    return 1f + (startFat - 1f) * exp(-SPRING_DAMPING * seconds) * cos(SPRING_SPEED * seconds)
}

internal fun MeadowSheepPhase.Held.isReadyToPop(): Boolean = elapsed >= POP_DELAY

internal fun MeadowSheepPhase.computeFat(): Float {
    return when (this) {
        MeadowSheepPhase.Hidden, MeadowSheepPhase.Standing, is MeadowSheepPhase.Growing -> 1f
        is MeadowSheepPhase.Held -> computeHeldFat()
        is MeadowSheepPhase.Settling -> computeSettlingFat()
        is MeadowSheepPhase.Vanishing -> startFat
    }
}

internal fun MeadowSheepPhase.computeScale(): Float {
    return when (this) {
        MeadowSheepPhase.Hidden -> 0f
        MeadowSheepPhase.Standing, is MeadowSheepPhase.Held, is MeadowSheepPhase.Settling -> 1f
        is MeadowSheepPhase.Growing -> computeOvershootProgress(computeProgress(elapsed, GROW_DURATION))
        is MeadowSheepPhase.Vanishing -> startScale * (1f - computeProgress(elapsed, duration))
    }
}

internal fun MeadowSheepPhase.advance(step: Duration): MeadowSheepPhase {
    return when (this) {
        MeadowSheepPhase.Hidden, MeadowSheepPhase.Standing -> this
        is MeadowSheepPhase.Held -> copy(elapsed = elapsed + step)
        is MeadowSheepPhase.Growing -> {
            if (elapsed + step < GROW_DURATION) copy(elapsed = elapsed + step) else MeadowSheepPhase.Standing
        }

        is MeadowSheepPhase.Settling -> {
            if (elapsed + step < SETTLE_DURATION) copy(elapsed = elapsed + step) else MeadowSheepPhase.Standing
        }

        is MeadowSheepPhase.Vanishing -> {
            if (elapsed + step < duration) copy(elapsed = elapsed + step) else MeadowSheepPhase.Hidden
        }
    }
}
