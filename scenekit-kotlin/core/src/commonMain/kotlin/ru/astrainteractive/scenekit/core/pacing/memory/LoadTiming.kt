package ru.astrainteractive.scenekit.core.pacing.memory

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import ru.astrainteractive.scenekit.core.pacing.model.LoadStage
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import kotlin.time.ComparableTimeMark
import kotlin.time.Duration
import kotlin.time.TimeSource

internal class LoadTiming(
    val sceneName: String,
    private val started: ComparableTimeMark,
    private val logger: SceneLogger,
    private val cacheStatsProvider: () -> String = { "" },
) {
    private val allProgramsCompiled = MutableStateFlow(false)
    private val stageDurations = Array(LoadStage.entries.size) { Duration.ZERO }
    private val milestones = arrayOfNulls<ComparableTimeMark>(LoadMilestone.entries.size)
    private var queueWaits: QueueWaits? = null
    private var isReported = false

    val areProgramsCompiled: StateFlow<Boolean> = allProgramsCompiled.asStateFlow()

    private fun formatOffset(milestone: LoadMilestone): String {
        val mark = milestones[milestone.ordinal] ?: return "-"
        return "${mark.minus(started).inWholeMilliseconds}ms"
    }

    private fun reportWhenComplete() {
        if (isReported) return
        val isBuilt = milestones[LoadMilestone.BUILT.ordinal] != null
        val isDrawnCompiled = milestones[LoadMilestone.DRAWN_COMPILED.ordinal] != null
        val isAllCompiled = milestones[LoadMilestone.ALL_COMPILED.ordinal] != null
        val isPresented = milestones[LoadMilestone.PRESENTED.ordinal] != null
        if (!isBuilt || !isDrawnCompiled || !isAllCompiled || !isPresented) return
        isReported = true
        val cacheStats = cacheStatsProvider.invoke()
        val cacheSuffix = if (cacheStats.isEmpty()) "" else " $cacheStats"
        val message = "scene=$sceneName opened=${formatOffset(LoadMilestone.OPENED)} " +
            "build=${formatOffset(LoadMilestone.BUILT)} " +
            "surfaceAvailable=${formatOffset(LoadMilestone.SURFACE_AVAILABLE)} " +
            "swapChainBound=${formatOffset(LoadMilestone.SWAP_CHAIN_BOUND)} " +
            "firstDrawIssued=${formatOffset(LoadMilestone.FIRST_DRAW)} " +
            "firstFrameProgramsCompiled=${formatOffset(LoadMilestone.DRAWN_COMPILED)} " +
            "allProgramsCompiled=${formatOffset(LoadMilestone.ALL_COMPILED)} " +
            "firstPresentedFrame=${formatOffset(LoadMilestone.PRESENTED)}$cacheSuffix"
        logger.info(TIMING_TAG, message)
    }

    fun addStageDuration(stage: LoadStage, duration: Duration) {
        stageDurations[stage.ordinal] += duration
    }

    inline fun <T> measure(stage: LoadStage, block: () -> T): T {
        val mark = TimeSource.Monotonic.markNow()
        try {
            return block.invoke()
        } finally {
            addStageDuration(stage, mark.elapsedNow())
        }
    }

    fun recordQueueWaits(engineWait: Duration, permitWait: Duration) {
        queueWaits = QueueWaits(engine = engineWait, permit = permitWait)
    }

    fun recordMilestone(milestone: LoadMilestone, at: ComparableTimeMark) {
        val index = milestone.ordinal
        if (milestones[index] != null) return
        milestones[index] = at
        if (milestone == LoadMilestone.BUILT) {
            val stages = LoadStage.entries.joinToString(" ") { stage ->
                "${stage.label}=${stageDurations[stage.ordinal].formatMillis()}ms"
            }
            val waits = queueWaits
            val message = "scene=$sceneName " +
                "engineWait=${waits?.engine?.formatMillis() ?: "-"}ms " +
                "permitWait=${waits?.permit?.formatMillis() ?: "-"}ms " +
                "$stages build=${at.minus(started).formatMillis()}ms"
            logger.info(LOAD_TAG, message)
        }
        if (milestone == LoadMilestone.ALL_COMPILED) allProgramsCompiled.value = true
        reportWhenComplete()
    }

    private data class QueueWaits(
        val engine: Duration,
        val permit: Duration,
    )

    private companion object {
        const val LOAD_TAG = "SceneKitLoad"
        const val TIMING_TAG = "SceneKitTiming"
    }
}
