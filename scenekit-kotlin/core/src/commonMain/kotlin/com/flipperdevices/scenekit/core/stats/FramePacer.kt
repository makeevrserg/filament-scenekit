package com.flipperdevices.scenekit.core.stats

import kotlin.math.ceil
import kotlin.math.max

internal class FramePacer(private val stats: FrameStatsCollector) {
    private var deadline = 0L

    fun shouldDraw(now: Long, targetFps: Int?): Boolean {
        stats.observeVsync(now)
        if (targetFps == null) {
            deadline = 0L
            return true
        }
        val interval = NANOS_PER_SECOND / targetFps
        if (now < deadline - stats.vsyncNanos / 2) {
            stats.capped(now)
            return false
        }
        deadline = if (now - deadline > interval) now + interval else deadline + interval
        return true
    }

    fun drawn(now: Long, renderThreadNanos: Long, targetFps: Int?) {
        val vsync = stats.vsyncNanos
        val expected = targetFps?.let { vsync * max(1, ceil(NANOS_PER_SECOND.toDouble() / it / vsync - VSYNC_ROUNDING).toInt()) } ?: vsync
        stats.frame(now, renderThreadNanos, expected)
    }

    private companion object {
        const val NANOS_PER_SECOND = 1_000_000_000L
        const val VSYNC_ROUNDING = 0.1
    }
}
