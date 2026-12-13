package ru.astrainteractive.scenekit.core.pacing.memory

import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.nanoseconds
import kotlin.time.Duration.Companion.seconds

internal class FramePacer {
    private var deadline: Duration? = null
    private var lastFrame: Duration? = null
    private val spacingNanos = LongArray(SPACING_SAMPLES)
    private var spacingCount = 0
    private var measuredPeriod: Duration = DEFAULT_PERIOD

    fun selectPeriod(displayPeriod: Duration): Duration {
        return if (displayPeriod > Duration.ZERO) displayPeriod else measuredPeriod
    }

    fun shouldDraw(
        frameTime: Duration,
        targetFps: Int?,
        displayPeriod: Duration,
    ): Boolean {
        val previousFrame = lastFrame
        if (previousFrame != null) {
            spacingNanos[spacingCount++] = frameTime.minus(previousFrame).inWholeNanoseconds
        }
        lastFrame = frameTime
        if (spacingCount >= SPACING_SAMPLES) {
            spacingNanos.sort()
            measuredPeriod = maxOf(spacingNanos[SPACING_SAMPLES / 2].nanoseconds, MIN_PERIOD)
            spacingCount = 0
        }
        if (targetFps == null) {
            deadline = null
            return true
        }
        val interval = ONE_SECOND / targetFps
        val currentDeadline = deadline
        if (currentDeadline != null && frameTime < currentDeadline - selectPeriod(displayPeriod) / 2) return false
        val nextDeadline = if (currentDeadline == null || frameTime - currentDeadline > interval) {
            frameTime + interval
        } else {
            currentDeadline + interval
        }
        deadline = nextDeadline
        return true
    }

    fun computeWakeOffset(
        frameTime: Duration,
        targetFps: Int?,
        displayPeriod: Duration,
    ): Duration {
        val currentDeadline = deadline ?: return Duration.ZERO
        if (targetFps == null || displayPeriod <= Duration.ZERO) return Duration.ZERO
        val untilEarliest = currentDeadline - displayPeriod / 2 - frameTime
        if (untilEarliest <= displayPeriod) return Duration.ZERO
        val periodNanos = displayPeriod.inWholeNanoseconds
        val vsyncsAhead = (untilEarliest.inWholeNanoseconds + periodNanos - 1) / periodNanos
        val waitNanos = (vsyncsAhead - 1) * periodNanos + periodNanos / WAKE_AFTER_VSYNC_DIVISOR
        return waitNanos.nanoseconds
    }

    private companion object {
        val ONE_SECOND = 1.seconds
        val DEFAULT_PERIOD = 16_666_667.nanoseconds
        val MIN_PERIOD = 4.milliseconds
        const val SPACING_SAMPLES = 60
        const val WAKE_AFTER_VSYNC_DIVISOR = 4
    }
}
