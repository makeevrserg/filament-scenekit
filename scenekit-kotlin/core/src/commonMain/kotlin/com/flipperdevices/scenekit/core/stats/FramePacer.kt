package com.flipperdevices.scenekit.core.stats

import kotlin.math.max

internal class FramePacer {
    private var deadline = 0L
    private var lastFrame = 0L
    private val spacing = LongArray(SPACING_SAMPLES)
    private var spacingCount = 0
    private var measuredPeriod = DEFAULT_PERIOD_NANOS

    fun shouldDraw(now: Long, targetFps: Int?, displayPeriodNanos: Long): Boolean {
        measureSpacing(now)
        if (targetFps == null) {
            deadline = 0L
            return true
        }
        val interval = NANOS_PER_SECOND / targetFps
        if (now < deadline - selectPeriod(displayPeriodNanos) / 2) return false
        deadline = if (now - deadline > interval) now + interval else deadline + interval
        return true
    }

    fun selectPeriod(displayPeriodNanos: Long): Long = if (displayPeriodNanos > 0L) displayPeriodNanos else measuredPeriod

    fun computeWakeTime(frameTime: Long, targetFps: Int?, displayPeriodNanos: Long): Long {
        if (targetFps == null || displayPeriodNanos <= 0L) return frameTime
        val untilEarliest = deadline - displayPeriodNanos / 2 - frameTime
        if (untilEarliest <= displayPeriodNanos) return frameTime
        val vsyncsAhead = (untilEarliest + displayPeriodNanos - 1) / displayPeriodNanos
        return frameTime + (vsyncsAhead - 1) * displayPeriodNanos + displayPeriodNanos / WAKE_AFTER_VSYNC_DIVISOR
    }

    private fun measureSpacing(now: Long) {
        if (lastFrame != 0L) spacing[spacingCount++] = now - lastFrame
        lastFrame = now
        if (spacingCount < SPACING_SAMPLES) return
        spacing.sort()
        measuredPeriod = max(spacing[SPACING_SAMPLES / 2], MIN_PERIOD_NANOS)
        spacingCount = 0
    }

    private companion object {
        const val NANOS_PER_SECOND = 1_000_000_000L
        const val DEFAULT_PERIOD_NANOS = 16_666_667L
        const val MIN_PERIOD_NANOS = 4_000_000L
        const val SPACING_SAMPLES = 60
        const val WAKE_AFTER_VSYNC_DIVISOR = 4
    }
}
