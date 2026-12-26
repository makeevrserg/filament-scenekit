package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.StateFlow
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.pacing.memory.FrameStatsCollector
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import kotlin.time.Duration

internal expect class SceneTarget(
    sceneEngine: SceneEngine,
    lane: RenderLane,
    timing: LoadTiming,
    frameStats: FrameStatsCollector,
    settingsApplierFactory: RenderSettingsApplier.Factory,
    rendererFactory: SceneRenderer.Factory,
    logger: SceneLogger,
) : AutoCloseable {
    val renderer: SceneRenderer?
    val stage: SceneStage
    val isFrameShown: StateFlow<Boolean>
    val hasPendingContentChange: Boolean
    val timing: LoadTiming

    suspend fun load(
        folder: SceneFolder,
        loadJob: Job,
        preloadedCore: PreloadedCoreHandle,
    ): SceneRenderer

    fun beginContentChange(): Long

    fun onContentApplied(generation: Long)

    fun draw(frameTime: Duration): Boolean

    override fun close()
}
