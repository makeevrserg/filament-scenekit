package ru.astrainteractive.scenekit.core.pacing.memory

import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import kotlin.time.Duration

internal class RenderBench(
    private val sceneName: String,
    private val logger: SceneLogger,
) {
    private val tickNanos = LongArray(WINDOW_FRAMES)
    private val receiveNanos = LongArray(WINDOW_FRAMES)
    private val compareNanos = LongArray(WINDOW_FRAMES)
    private val applyNanos = LongArray(WINDOW_FRAMES)
    private val kotlinNanos = LongArray(WINDOW_FRAMES)
    private var frames = 0

    var uploads: Int = 0
    var uploadBytes: Long = 0L
    var transforms: Int = 0

    private fun formatSummary(values: LongArray): String {
        values.sort()
        val mean = values.sum() / values.size / NANOS_PER_MICRO
        val p95Index = values.size.times(P95).toInt().coerceAtMost(values.size - 1)
        val p95 = values[p95Index] / NANOS_PER_MICRO
        return "$mean/$p95/${values.last() / NANOS_PER_MICRO}us"
    }

    fun recordFrame(
        tick: Duration,
        receive: Duration,
        compare: Duration,
        apply: Duration,
        isDebugLogs: Boolean,
    ) {
        tickNanos[frames] = tick.inWholeNanoseconds
        receiveNanos[frames] = receive.inWholeNanoseconds
        compareNanos[frames] = compare.inWholeNanoseconds
        applyNanos[frames] = apply.inWholeNanoseconds
        val kotlinDuration = receive + compare + apply
        kotlinNanos[frames] = kotlinDuration.inWholeNanoseconds
        frames++
        if (frames < WINDOW_FRAMES) return
        if (isDebugLogs) {
            val message = "scene=$sceneName frames=$frames tick=${formatSummary(tickNanos)} " +
                "receive=${formatSummary(receiveNanos)} compare=${formatSummary(compareNanos)} " +
                "apply=${formatSummary(applyNanos)} kotlin=${formatSummary(kotlinNanos)} " +
                "uploads=$uploads uploadKb=${uploadBytes / BYTES_PER_KB} transforms=$transforms"
            logger.info(COST_TAG, message)
        }
        frames = 0
        uploads = 0
        uploadBytes = 0L
        transforms = 0
    }

    fun recordReset(elapsed: Duration) {
        logger.info(RESET_TAG, "scene=$sceneName restart=${elapsed.inWholeMicroseconds}us")
    }

    private companion object {
        const val COST_TAG = "SceneKitFrameCost"
        const val RESET_TAG = "SceneKitReset"
        const val WINDOW_FRAMES = 300
        const val NANOS_PER_MICRO = 1_000L
        const val BYTES_PER_KB = 1024L
        const val P95 = 0.95
    }
}
