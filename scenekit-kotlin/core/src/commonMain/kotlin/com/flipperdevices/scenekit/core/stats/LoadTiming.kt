package com.flipperdevices.scenekit.core.stats

import kotlin.time.TimeSource
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

internal enum class LoadStage(val label: String) {
    MANIFEST_READ("manifestRead"),
    RUST_LOAD("rustLoad"),
    DESCRIPTION("description"),
    FIRST_FRAME("firstFrame"),
    LOOK("look"),
    MATERIALS("materials"),
    IMAGE_ARRAYS("imageArrays"),
    GEOMETRY("geometry"),
    NODES("nodes"),
    FIRST_APPLY("firstApply"),
    FINISH("finish"),
}

internal class LoadTiming(private val startedNanos: Long) {
    private val allProgramsCompiled = MutableStateFlow(false)
    val areProgramsCompiled: StateFlow<Boolean> = allProgramsCompiled.asStateFlow()
    var sceneName: String = UNNAMED_SCENE
    private val stageNanos = LongArray(LoadStage.entries.size)
    private var engineWaitNanos: Long? = null
    private var permitWaitNanos: Long? = null
    private var openedNanos: Long? = null
    private var builtNanos: Long? = null
    private var surfaceAvailableNanos: Long? = null
    private var swapChainBoundNanos: Long? = null
    private var firstDrawNanos: Long? = null
    private var drawnCompiledNanos: Long? = null
    private var allCompiledNanos: Long? = null
    private var presentedNanos: Long? = null
    private var isReported = false

    inline fun <T> measure(stage: LoadStage, block: () -> T): T {
        val started = TimeSource.Monotonic.markNow()
        try {
            return block()
        } finally {
            addStageNanos(stage, started.elapsedNow().inWholeNanoseconds)
        }
    }

    fun addStageNanos(stage: LoadStage, nanos: Long) {
        stageNanos[stage.ordinal] += nanos
    }

    fun markQueued(engineWait: Long, permitWait: Long) {
        engineWaitNanos = engineWait
        permitWaitNanos = permitWait
    }

    fun markOpened(now: Long) {
        openedNanos = openedNanos ?: now
    }

    fun markBuilt(now: Long) {
        if (builtNanos != null) return
        builtNanos = now
        reportStages(now)
        reportWhenComplete()
    }

    fun markSurfaceAvailable(now: Long) {
        surfaceAvailableNanos = surfaceAvailableNanos ?: now
    }

    fun markSwapChainBound(now: Long) {
        swapChainBoundNanos = swapChainBoundNanos ?: now
    }

    fun markFirstDraw(now: Long) {
        firstDrawNanos = firstDrawNanos ?: now
    }

    fun markDrawnProgramsCompiled(now: Long) {
        drawnCompiledNanos = drawnCompiledNanos ?: now
        reportWhenComplete()
    }

    fun markAllProgramsCompiled(now: Long) {
        allCompiledNanos = allCompiledNanos ?: now
        allProgramsCompiled.value = true
        reportWhenComplete()
    }

    fun markPresented(now: Long) {
        if (presentedNanos != null) return
        presentedNanos = now
        reportWhenComplete()
    }

    private fun reportStages(built: Long) {
        val stages = LoadStage.entries.joinToString(" ") { stage -> "${stage.label}=${formatNanosAsMillis(stageNanos[stage.ordinal])}ms" }
        println(
            "SceneKitLoad scene=$sceneName " +
                "engineWait=${engineWaitNanos?.let(::formatNanosAsMillis) ?: "-"}ms " +
                "permitWait=${permitWaitNanos?.let(::formatNanosAsMillis) ?: "-"}ms " +
                "$stages build=${formatNanosAsMillis(built - startedNanos)}ms",
        )
    }

    private fun reportWhenComplete() {
        if (isReported) return
        val built = builtNanos ?: return
        val drawnCompiled = drawnCompiledNanos ?: return
        val allCompiled = allCompiledNanos ?: return
        val presented = presentedNanos ?: return
        isReported = true
        println(
            "SceneKitTiming scene=$sceneName opened=${formatMillis(openedNanos)} " +
                "build=${computeMillis(built)}ms " +
                "surfaceAvailable=${formatMillis(surfaceAvailableNanos)} " +
                "swapChainBound=${formatMillis(swapChainBoundNanos)} " +
                "firstDrawIssued=${formatMillis(firstDrawNanos)} " +
                "firstFrameProgramsCompiled=${computeMillis(drawnCompiled)}ms " +
                "allProgramsCompiled=${computeMillis(allCompiled)}ms " +
                "firstPresentedFrame=${computeMillis(presented)}ms",
        )
    }

    private fun formatMillis(at: Long?): String = at?.let { nanos -> "${computeMillis(nanos)}ms" } ?: "-"

    private fun computeMillis(at: Long): Long = (at - startedNanos) / NANOS_PER_MILLI

    private companion object {
        const val NANOS_PER_MILLI = 1_000_000L
        const val UNNAMED_SCENE = "-"
    }
}

internal fun formatNanosAsMillis(nanos: Long): String {
    val tenths = nanos / NANOS_PER_TENTH_MILLI
    return "${tenths / TENTHS_PER_MILLI}.${tenths % TENTHS_PER_MILLI}"
}

private const val NANOS_PER_TENTH_MILLI = 100_000L
private const val TENTHS_PER_MILLI = 10L
