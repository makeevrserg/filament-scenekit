package ru.astrainteractive.scenekit.core.pacing.memory

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.pacing.api.GpuFrameMetricsProvider
import ru.astrainteractive.scenekit.core.pacing.model.FrameStats
import ru.astrainteractive.scenekit.core.pacing.model.FrameTotals
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.roundToInt
import kotlin.time.Duration
import kotlin.time.Duration.Companion.nanoseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.DurationUnit

internal class FrameStatsCollector(
    private val logger: SceneLogger,
    private val window: Duration = DEFAULT_WINDOW,
    private val capacity: Int = MAX_SAMPLES,
) {
    private val latest = MutableStateFlow<FrameStats?>(null)
    private val totalsState = MutableStateFlow(FrameTotals(framesDrawn = 0L, vsyncsMissed = 0L))
    private val intervalsNanos = LongArray(capacity)
    private val sortedNanos = LongArray(capacity)
    private var windowStartedAt: Duration? = null
    private var windowSampleCount = 0
    private var windowDrawn = 0
    private var windowDropped = 0
    private var windowCapped = 0
    private var windowMissed = 0
    private var windowRenderSum: Duration = Duration.ZERO
    private var windowRenderMax: Duration = Duration.ZERO
    private var totalFramesDrawn = 0L
    private var totalVsyncsMissed = 0L
    private var lastDrawn: Duration? = null
    private var isDebugLogs = false

    var vsyncPeriod: Duration = DEFAULT_VSYNC_PERIOD
        private set
    val stats: StateFlow<FrameStats?> = latest.asStateFlow()
    val totals: StateFlow<FrameTotals> = totalsState.asStateFlow()

    private fun computePercentile(fraction: Float, sampleCount: Int): Duration {
        if (sampleCount == 0) return Duration.ZERO
        val maxIndex = sampleCount - 1
        val index = maxIndex.times(fraction).toInt()
        return sortedNanos[index].nanoseconds
    }

    fun updateVsyncPeriod(period: Duration) {
        if (period > Duration.ZERO) vsyncPeriod = period
    }

    fun updateDebugLogs(isEnabled: Boolean) {
        isDebugLogs = isEnabled
    }

    fun recordDropped() {
        windowDropped += 1
    }

    fun recordCapped(frames: Int) {
        if (frames == 0) return
        windowCapped += frames
    }

    fun resetLastDrawn() {
        lastDrawn = null
    }

    fun flushWindow(frameTime: Duration, gpuMetrics: GpuFrameMetricsProvider) {
        val startedAt = windowStartedAt ?: frameTime.also { started ->
            windowStartedAt = started
        }
        val elapsed = frameTime - startedAt
        if (elapsed < window) return
        val sampleCount = windowSampleCount
        val drawn = windowDrawn
        val dropped = windowDropped
        val capped = windowCapped
        val missed = windowMissed
        val renderSum = windowRenderSum
        val renderMax = windowRenderMax
        intervalsNanos.copyInto(
            destination = sortedNanos,
            destinationOffset = 0,
            startIndex = 0,
            endIndex = sampleCount,
        )
        sortedNanos.sort(0, sampleCount)
        val elapsedSeconds = elapsed.toDouble(DurationUnit.SECONDS).toFloat()
        val averageFps = if (elapsedSeconds > 0f) drawn / elapsedSeconds else 0f
        val renderAverage = if (drawn == 0) Duration.ZERO else renderSum / drawn
        val snapshot = FrameStats(
            window = elapsed,
            framesRendered = drawn,
            framesDropped = dropped,
            framesCapped = capped,
            missedVsyncs = missed,
            averageFps = averageFps,
            frameTimeP50 = computePercentile(0.5f, sampleCount),
            frameTimeP95 = computePercentile(0.95f, sampleCount),
            frameTimeMax = computePercentile(1f, sampleCount),
            renderThreadAverage = renderAverage,
            renderThreadMax = renderMax,
            resolutionScale = gpuMetrics.readResolutionScale(),
            gpuFrameDuration = gpuMetrics.readGpuFrameDuration(),
        )
        if (isDebugLogs) {
            val message = "fps=${snapshot.averageFps} rendered=$drawn capped=$capped " +
                "missed=$missed dropped=$dropped " +
                "p50=${snapshot.frameTimeP50.formatMillis()}ms p95=${snapshot.frameTimeP95.formatMillis()}ms " +
                "max=${snapshot.frameTimeMax.formatMillis()}ms vsync=${vsyncPeriod.inWholeMicroseconds}us"
            logger.info(LOG_TAG, message)
        }
        windowStartedAt = frameTime
        windowSampleCount = 0
        windowDrawn = 0
        windowDropped = 0
        windowCapped = 0
        windowMissed = 0
        windowRenderSum = Duration.ZERO
        windowRenderMax = Duration.ZERO
        totalsState.value = FrameTotals(
            framesDrawn = totalFramesDrawn,
            vsyncsMissed = totalVsyncsMissed,
        )
        latest.value = snapshot
    }

    fun recordUnchanged(frameTime: Duration, gpuMetrics: GpuFrameMetricsProvider) {
        lastDrawn = null
        flushWindow(frameTime, gpuMetrics)
    }

    fun recordFrame(
        frameTime: Duration,
        renderThreadDuration: Duration,
        targetFps: Int?,
        gpuMetrics: GpuFrameMetricsProvider,
    ) {
        val activeVsync = if (vsyncPeriod > Duration.ZERO) vsyncPeriod else DEFAULT_VSYNC_PERIOD
        val expected = if (targetFps == null) {
            activeVsync
        } else {
            val vsyncSeconds = activeVsync.toDouble(DurationUnit.SECONDS)
            val vsyncsPerFrame = ceil(1.0 / targetFps / vsyncSeconds - VSYNC_ROUNDING).toInt()
            activeVsync * max(1, vsyncsPerFrame)
        }
        val previousDrawn = lastDrawn
        val canRecordSample = previousDrawn != null && windowSampleCount < capacity
        val skipped = if (previousDrawn != null) {
            val interval = frameTime - previousDrawn
            if (canRecordSample) {
                intervalsNanos[windowSampleCount] = interval.inWholeNanoseconds
                windowSampleCount += 1
            }
            if (interval * 2 > expected * 3) interval.div(expected).roundToInt() - 1 else 0
        } else {
            0
        }
        windowDrawn += 1
        windowMissed += skipped
        windowRenderSum += renderThreadDuration
        windowRenderMax = maxOf(windowRenderMax, renderThreadDuration)
        totalFramesDrawn += 1L
        totalVsyncsMissed += skipped
        lastDrawn = frameTime
        flushWindow(frameTime, gpuMetrics)
    }

    private companion object {
        const val LOG_TAG = "SceneKitPacing"
        const val MAX_SAMPLES = 2048
        val DEFAULT_WINDOW = 1.seconds
        val DEFAULT_VSYNC_PERIOD = 16_666_667.nanoseconds
        const val VSYNC_ROUNDING = 0.1
    }
}
