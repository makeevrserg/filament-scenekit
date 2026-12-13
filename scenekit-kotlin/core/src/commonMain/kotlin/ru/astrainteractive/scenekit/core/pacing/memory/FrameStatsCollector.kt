package ru.astrainteractive.scenekit.core.pacing.memory

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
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
    private var windowState = WindowState.EMPTY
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
        windowState = windowState.copy(dropped = windowState.dropped + 1)
    }

    fun recordCapped(frames: Int) {
        if (frames == 0) return
        windowState = windowState.copy(capped = windowState.capped + frames)
    }

    fun resetLastDrawn() {
        lastDrawn = null
    }

    fun flushWindow(frameTime: Duration, gpuMetrics: GpuFrameMetricsProvider) {
        val current = windowState
        val startedAt = current.startedAt ?: frameTime.also { started ->
            windowState = current.copy(startedAt = started)
        }
        val elapsed = frameTime - startedAt
        if (elapsed < window) return
        intervalsNanos.copyInto(
            destination = sortedNanos,
            destinationOffset = 0,
            startIndex = 0,
            endIndex = current.sampleCount,
        )
        sortedNanos.sort(0, current.sampleCount)
        val elapsedSeconds = elapsed.toDouble(DurationUnit.SECONDS).toFloat()
        val averageFps = if (elapsedSeconds > 0f) current.drawn / elapsedSeconds else 0f
        val renderAverage = if (current.drawn == 0) Duration.ZERO else current.renderSum / current.drawn
        val snapshot = FrameStats(
            window = elapsed,
            framesRendered = current.drawn,
            framesDropped = current.dropped,
            framesCapped = current.capped,
            missedVsyncs = current.missed,
            averageFps = averageFps,
            frameTimeP50 = computePercentile(0.5f, current.sampleCount),
            frameTimeP95 = computePercentile(0.95f, current.sampleCount),
            frameTimeMax = computePercentile(1f, current.sampleCount),
            renderThreadAverage = renderAverage,
            renderThreadMax = current.renderMax,
            resolutionScale = gpuMetrics.readResolutionScale(),
            gpuFrameDuration = gpuMetrics.readGpuFrameDuration(),
        )
        if (isDebugLogs) {
            val message = "fps=${snapshot.averageFps} rendered=${current.drawn} capped=${current.capped} " +
                "missed=${current.missed} dropped=${current.dropped} " +
                "p50=${snapshot.frameTimeP50.formatMillis()}ms p95=${snapshot.frameTimeP95.formatMillis()}ms " +
                "max=${snapshot.frameTimeMax.formatMillis()}ms vsync=${vsyncPeriod.inWholeMicroseconds}us"
            logger.info(LOG_TAG, message)
        }
        windowState = WindowState.EMPTY.copy(startedAt = frameTime)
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
        val current = windowState
        val previousDrawn = lastDrawn
        val canRecordSample = previousDrawn != null && current.sampleCount < capacity
        val skipped = if (previousDrawn != null) {
            val interval = frameTime - previousDrawn
            if (canRecordSample) intervalsNanos[current.sampleCount] = interval.inWholeNanoseconds
            if (interval * 2 > expected * 3) interval.div(expected).roundToInt() - 1 else 0
        } else {
            0
        }
        val nextSampleCount = if (canRecordSample) current.sampleCount + 1 else current.sampleCount
        windowState = current.copy(
            sampleCount = nextSampleCount,
            drawn = current.drawn + 1,
            missed = current.missed + skipped,
            renderSum = current.renderSum + renderThreadDuration,
            renderMax = maxOf(current.renderMax, renderThreadDuration),
        )
        totalsState.update { totals ->
            totals.copy(
                framesDrawn = totals.framesDrawn + 1,
                vsyncsMissed = totals.vsyncsMissed + skipped,
            )
        }
        lastDrawn = frameTime
        flushWindow(frameTime, gpuMetrics)
    }

    private data class WindowState(
        val startedAt: Duration?,
        val sampleCount: Int,
        val drawn: Int,
        val dropped: Int,
        val capped: Int,
        val missed: Int,
        val renderSum: Duration,
        val renderMax: Duration,
    ) {
        companion object {
            val EMPTY = WindowState(
                startedAt = null,
                sampleCount = 0,
                drawn = 0,
                dropped = 0,
                capped = 0,
                missed = 0,
                renderSum = Duration.ZERO,
                renderMax = Duration.ZERO,
            )
        }
    }

    private companion object {
        const val LOG_TAG = "SceneKitPacing"
        const val MAX_SAMPLES = 2048
        val DEFAULT_WINDOW = 1.seconds
        val DEFAULT_VSYNC_PERIOD = 16_666_667.nanoseconds
        const val VSYNC_ROUNDING = 0.1
    }
}
