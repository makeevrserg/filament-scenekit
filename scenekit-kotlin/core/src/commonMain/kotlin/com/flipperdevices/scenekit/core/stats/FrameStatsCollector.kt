package com.flipperdevices.scenekit.core.stats

import com.flipperdevices.scenekit.core.model.FrameStats
import kotlin.math.max
import kotlin.math.roundToInt
import com.flipperdevices.scenekit.core.model.FrameTotals
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow


internal class FrameStatsCollector(private val capacity: Int = MAX_SAMPLES) {
    var windowNanos: Long = DEFAULT_WINDOW_NANOS
    private val latest = MutableStateFlow<FrameStats?>(null)
    val stats: StateFlow<FrameStats?> = latest.asStateFlow()
    var resolutionScale: () -> Float? = { null }
    var gpuFrameMillis: () -> Float? = { null }

    var vsyncNanos: Long = DEFAULT_VSYNC_NANOS
        private set

    private val intervals = LongArray(capacity)
    private val sorted = LongArray(capacity)
    private val vsyncDeltas = LongArray(capacity)
    private var count = 0
    private var vsyncCount = 0
    private var windowStart = 0L
    private var lastVsync = 0L
    private var lastDrawn = 0L
    private var drawn = 0
    private var dropped = 0
    private var capped = 0
    private var missed = 0
    private var mainSum = 0L
    private var mainMax = 0L
    private var totalDrawn = 0L
    private var totalMissed = 0L

    fun totals(): FrameTotals = FrameTotals(framesDrawn = totalDrawn, vsyncsMissed = totalMissed)

    fun dropped() {
        dropped++
    }

    fun observeVsync(now: Long) {
        if (lastVsync != 0L && vsyncCount < capacity) vsyncDeltas[vsyncCount++] = now - lastVsync
        lastVsync = now
    }

    fun capped(now: Long) {
        capped++
        closeWindow(now)
    }

    fun frame(now: Long, mainThreadNanos: Long, expectedNanos: Long) {
        drawn++
        totalDrawn++
        mainSum += mainThreadNanos
        mainMax = max(mainMax, mainThreadNanos)
        if (lastDrawn != 0L) {
            val interval = now - lastDrawn
            if (count < capacity) intervals[count++] = interval
            if (interval * 2 > expectedNanos * 3) {
                val skipped = (interval.toDouble() / expectedNanos).roundToInt() - 1
                missed += skipped
                totalMissed += skipped
            }
        }
        lastDrawn = now
        closeWindow(now)
    }

    private fun closeWindow(now: Long) {
        if (windowStart == 0L) windowStart = now
        val elapsed = now - windowStart
        if (elapsed < windowNanos) return
        val rendered = max(drawn - dropped, 0)
        intervals.copyInto(sorted, 0, 0, count)
        sorted.sort(0, count)
        val stats = FrameStats(
            windowMillis = elapsed / NANOS_PER_MILLI,
            framesRendered = rendered,
            framesDropped = dropped,
            framesCapped = capped,
            missedVsyncs = missed,
            averageFps = rendered * NANOS_PER_SECOND / elapsed,
            frameTimeP50Millis = percentile(0.5f),
            frameTimeP95Millis = percentile(0.95f),
            frameTimeMaxMillis = percentile(1f),
            mainThreadAverageMillis = if (drawn == 0) 0f else mainSum / NANOS_PER_MILLI / drawn,
            mainThreadMaxMillis = mainMax / NANOS_PER_MILLI,
            resolutionScale = resolutionScale(),
            gpuFrameMillis = gpuFrameMillis(),
        )
        estimateVsync()
        windowStart = now
        count = 0
        drawn = 0
        dropped = 0
        capped = 0
        missed = 0
        mainSum = 0L
        mainMax = 0L
        latest.value = stats
    }

    private fun estimateVsync() {
        if (vsyncCount > 0) {
            vsyncDeltas.copyInto(sorted, 0, 0, vsyncCount)
            sorted.sort(0, vsyncCount)
            vsyncNanos = max(sorted[vsyncCount / 2], MIN_VSYNC_NANOS)
        }
        vsyncCount = 0
    }

    private fun percentile(fraction: Float): Float =
        if (count == 0) 0f else sorted[((count - 1) * fraction).toInt()] / NANOS_PER_MILLI

    private companion object {
        const val MAX_SAMPLES = 2048
        const val DEFAULT_WINDOW_NANOS = 1_000_000_000L
        const val DEFAULT_VSYNC_NANOS = 16_666_667L
        const val MIN_VSYNC_NANOS = 4_000_000L
        const val NANOS_PER_MILLI = 1_000_000f
        const val NANOS_PER_SECOND = 1_000_000_000f
    }
}
