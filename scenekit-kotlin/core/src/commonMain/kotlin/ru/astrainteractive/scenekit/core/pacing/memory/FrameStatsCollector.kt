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
    private val capacity: Int = MAX_SAMPLES,
) {
    private val latest = MutableStateFlow<FrameStats?>(null)
    private val totalsState = MutableStateFlow(FrameTotals(framesDrawn = 0L, vsyncsMissed = 0L))
    private val intervalsNanos = LongArray(capacity)
    private val sortedNanos = LongArray(capacity)
    private var gpuMetricsProvider: GpuFrameMetricsProvider? = null
    private var count = 0
    private var windowStart: Duration? = null
    private var lastDrawn: Duration? = null
    private var drawn = 0
    private var dropped = 0
    private var capped = 0
    private var missed = 0
    private var renderSum: Duration = Duration.ZERO
    private var renderMax: Duration = Duration.ZERO

    var window: Duration = DEFAULT_WINDOW
    var vsyncPeriod: Duration = DEFAULT_VSYNC_PERIOD
    var isDebugLogs: Boolean = false
    val stats: StateFlow<FrameStats?> = latest.asStateFlow()
    val totals: StateFlow<FrameTotals> = totalsState.asStateFlow()

    private fun computePercentile(fraction: Float): Duration {
        if (count == 0) return Duration.ZERO
        val maxIndex = count - 1
        val index = maxIndex.times(fraction).toInt()
        return sortedNanos[index].nanoseconds
    }

    fun attachGpuMetricsProvider(provider: GpuFrameMetricsProvider) {
        gpuMetricsProvider = provider
    }

    fun recordDropped() {
        dropped++
    }

    fun recordCapped(frames: Int) {
        capped += frames
    }

    fun flushWindow(frameTime: Duration) {
        val currentStart = windowStart ?: frameTime.also { started -> windowStart = started }
        val elapsed = frameTime - currentStart
        if (elapsed < window) return
        intervalsNanos.copyInto(
            destination = sortedNanos,
            destinationOffset = 0,
            startIndex = 0,
            endIndex = count,
        )
        sortedNanos.sort(0, count)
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
            frameTimeP50 = computePercentile(0.5f),
            frameTimeP95 = computePercentile(0.95f),
            frameTimeMax = computePercentile(1f),
            renderThreadAverage = renderAverage,
            renderThreadMax = renderMax,
            resolutionScale = gpuMetricsProvider?.readResolutionScale(),
            gpuFrameDuration = gpuMetricsProvider?.readGpuFrameDuration(),
        )
        if (isDebugLogs) {
            val message = "fps=${snapshot.averageFps} rendered=$drawn capped=$capped missed=$missed dropped=$dropped " +
                "p50=${snapshot.frameTimeP50.formatMillis()}ms p95=${snapshot.frameTimeP95.formatMillis()}ms " +
                "max=${snapshot.frameTimeMax.formatMillis()}ms vsync=${vsyncPeriod.inWholeMicroseconds}us"
            logger.info(LOG_TAG, message)
        }
        windowStart = frameTime
        count = 0
        drawn = 0
        dropped = 0
        capped = 0
        missed = 0
        renderSum = Duration.ZERO
        renderMax = Duration.ZERO
        latest.value = snapshot
    }

    fun resetLastDrawn() {
        lastDrawn = null
    }

    fun recordUnchanged(frameTime: Duration) {
        lastDrawn = null
        flushWindow(frameTime)
    }

    fun recordFrame(
        frameTime: Duration,
        renderThreadDuration: Duration,
        targetFps: Int?,
    ) {
        val activeVsync = if (vsyncPeriod > Duration.ZERO) vsyncPeriod else DEFAULT_VSYNC_PERIOD
        val expected = if (targetFps == null) {
            activeVsync
        } else {
            val vsyncSeconds = activeVsync.toDouble(DurationUnit.SECONDS)
            val vsyncsPerFrame = ceil(1.0 / targetFps / vsyncSeconds - VSYNC_ROUNDING).toInt()
            activeVsync * max(1, vsyncsPerFrame)
        }
        drawn++
        renderSum += renderThreadDuration
        renderMax = maxOf(renderMax, renderThreadDuration)
        val previousDrawn = lastDrawn
        val skipped = if (previousDrawn != null) {
            val interval = frameTime - previousDrawn
            if (count < capacity) intervalsNanos[count++] = interval.inWholeNanoseconds
            if (interval * 2 > expected * 3) interval.div(expected).roundToInt() - 1 else 0
        } else {
            0
        }
        missed += skipped
        totalsState.update { current ->
            current.copy(
                framesDrawn = current.framesDrawn + 1,
                vsyncsMissed = current.vsyncsMissed + skipped,
            )
        }
        lastDrawn = frameTime
        flushWindow(frameTime)
    }

    private companion object {
        const val LOG_TAG = "SceneKitPacing"
        const val MAX_SAMPLES = 2048
        val DEFAULT_WINDOW = 1.seconds
        val DEFAULT_VSYNC_PERIOD = 16_666_667.nanoseconds
        const val VSYNC_ROUNDING = 0.1
    }
}
