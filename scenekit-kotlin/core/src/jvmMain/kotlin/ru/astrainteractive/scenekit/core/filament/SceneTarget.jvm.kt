package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.StateFlow
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.pacing.memory.FrameStatsCollector
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import kotlin.time.Duration
import kotlin.time.TimeSource

internal actual class SceneTarget actual constructor(
    sceneEngine: SceneEngine,
    lane: RenderLane,
    actual val timing: LoadTiming,
    frameStats: FrameStatsCollector,
    settingsApplierFactory: RenderSettingsApplier.Factory,
    private val rendererFactory: SceneRenderer.Factory,
    logger: SceneLogger,
) : AutoCloseable {
    private var loadedRenderer: SceneRenderer? = null

    actual val stage: SceneStage = SceneStage(
        sceneEngine = sceneEngine,
        frameStats = frameStats,
        settingsApplierFactory = settingsApplierFactory,
        scalesInView = false,
    )
    val offscreen: OffscreenTarget = OffscreenTarget(stage, lane)
    actual val renderer: SceneRenderer?
        get() = loadedRenderer
    actual val isFrameShown: StateFlow<Boolean>
        get() = offscreen.isFrameShown
    actual val hasPendingContentChange: Boolean
        get() = offscreen.hasPendingContentChange

    actual suspend fun load(
        folder: SceneFolder,
        loadJob: Job,
        preloadedCore: PreloadedCoreHandle,
    ): SceneRenderer {
        return try {
            val loaded = rendererFactory.invoke(
                stage = stage,
                folder = folder,
                loadJob = loadJob,
                timing = timing,
                preloadedCore = preloadedCore,
            )
            loaded.build()
            loadedRenderer = loaded
            timing.recordMilestone(LoadMilestone.BUILT, TimeSource.Monotonic.markNow())
            loaded
        } catch (t: Throwable) {
            folder.releaseCache()
            throw t
        }
    }

    actual fun beginContentChange(): Long = offscreen.beginContentChange()

    actual fun onContentApplied(generation: Long) {
        offscreen.onContentApplied(generation)
    }

    actual fun draw(frameTime: Duration): Boolean {
        val isPresented = offscreen.renderFrame() != null
        if (isPresented) {
            timing.recordMilestone(LoadMilestone.PRESENTED, TimeSource.Monotonic.markNow())
            loadedRenderer?.onFirstFramePresented()
        }
        return isPresented
    }

    actual override fun close() {
        loadedRenderer?.close()
        offscreen.close()
    }
}
