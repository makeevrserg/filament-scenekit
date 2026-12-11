package com.flipperdevices.scenekit.core.stats

internal class RenderBench(private val sceneName: String, private val debugLogs: () -> Boolean) {
    private val tick = LongArray(WINDOW_FRAMES)
    private val receive = LongArray(WINDOW_FRAMES)
    private val compare = LongArray(WINDOW_FRAMES)
    private val apply = LongArray(WINDOW_FRAMES)
    private val kotlin = LongArray(WINDOW_FRAMES)
    private var frames = 0
    var uploads = 0
    var uploadBytes = 0L
    var transforms = 0

    fun record(tickNanos: Long, receiveNanos: Long, compareNanos: Long, applyNanos: Long) {
        tick[frames] = tickNanos
        receive[frames] = receiveNanos
        compare[frames] = compareNanos
        apply[frames] = applyNanos
        kotlin[frames] = receiveNanos + compareNanos + applyNanos
        frames++
        if (frames == WINDOW_FRAMES) report()
    }

    fun reset(nanos: Long) {
        println("SceneKitReset scene=$sceneName restart=${nanos / NANOS_PER_MICRO}us")
    }

    private fun report() {
        if (debugLogs()) println(
            "SceneKitFrameCost scene=$sceneName frames=$frames tick=${summarize(tick)} receive=${summarize(receive)} " +
                "compare=${summarize(compare)} apply=${summarize(apply)} kotlin=${summarize(kotlin)} " +
                "uploads=$uploads uploadKb=${uploadBytes / BYTES_PER_KB} transforms=$transforms",
        )
        frames = 0
        uploads = 0
        uploadBytes = 0L
        transforms = 0
    }

    private fun summarize(values: LongArray): String {
        values.sort()
        val mean = values.sum() / values.size / NANOS_PER_MICRO
        val p95 = values[(values.size * P95).toInt().coerceAtMost(values.size - 1)] / NANOS_PER_MICRO
        return "${mean}/${p95}/${values.last() / NANOS_PER_MICRO}us"
    }

    private companion object {
        const val WINDOW_FRAMES = 300
        const val NANOS_PER_MICRO = 1_000L
        const val BYTES_PER_KB = 1024L
        const val P95 = 0.95
    }
}
