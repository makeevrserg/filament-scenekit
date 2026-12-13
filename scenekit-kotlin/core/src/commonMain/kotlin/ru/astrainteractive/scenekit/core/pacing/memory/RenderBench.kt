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
    private var counters = FrameCounters.EMPTY

    private fun formatSummary(values: LongArray): String {
        values.sort()
        val mean = values.sum() / values.size / NANOS_PER_MICRO
        val p95Index = values.size.times(P95).toInt().coerceAtMost(values.size - 1)
        val p95 = values[p95Index] / NANOS_PER_MICRO
        return "$mean/$p95/${values.last() / NANOS_PER_MICRO}us"
    }

    fun recordUpload(bytes: Int) {
        counters = counters.copy(
            uploads = counters.uploads + 1,
            uploadBytes = counters.uploadBytes + bytes,
        )
    }

    fun recordTransform() {
        counters = counters.copy(transforms = counters.transforms + 1)
    }

    fun recordFrame(
        tick: Duration,
        receive: Duration,
        compare: Duration,
        apply: Duration,
        isDebugLogs: Boolean,
    ) {
        val current = counters
        val index = current.frames
        tickNanos[index] = tick.inWholeNanoseconds
        receiveNanos[index] = receive.inWholeNanoseconds
        compareNanos[index] = compare.inWholeNanoseconds
        applyNanos[index] = apply.inWholeNanoseconds
        val kotlinDuration = receive + compare + apply
        kotlinNanos[index] = kotlinDuration.inWholeNanoseconds
        val nextFrames = index + 1
        if (nextFrames < WINDOW_FRAMES) {
            counters = current.copy(frames = nextFrames)
            return
        }
        if (isDebugLogs) {
            val message = "scene=$sceneName frames=$nextFrames tick=${formatSummary(tickNanos)} " +
                "receive=${formatSummary(receiveNanos)} compare=${formatSummary(compareNanos)} " +
                "apply=${formatSummary(applyNanos)} kotlin=${formatSummary(kotlinNanos)} " +
                "uploads=${current.uploads} uploadKb=${current.uploadBytes / BYTES_PER_KB} " +
                "transforms=${current.transforms}"
            logger.info(COST_TAG, message)
        }
        counters = FrameCounters.EMPTY
    }

    fun recordReset(elapsed: Duration) {
        logger.info(RESET_TAG, "scene=$sceneName restart=${elapsed.inWholeMicroseconds}us")
    }

    private data class FrameCounters(
        val frames: Int,
        val uploads: Int,
        val uploadBytes: Long,
        val transforms: Int,
    ) {
        companion object {
            val EMPTY = FrameCounters(
                frames = 0,
                uploads = 0,
                uploadBytes = 0L,
                transforms = 0,
            )
        }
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
