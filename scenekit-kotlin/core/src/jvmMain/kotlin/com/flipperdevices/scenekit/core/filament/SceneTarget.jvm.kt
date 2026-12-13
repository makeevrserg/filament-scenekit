package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.image.ImageIoDecoder
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.flipperdevices.scenekit.core.stats.LoadTiming
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.StateFlow

internal actual class SceneTarget actual constructor(
    sceneEngine: SceneEngine,
    private val lane: RenderLane,
) : AutoCloseable {
    actual val timing = LoadTiming(System.nanoTime())
    val offscreen = OffscreenTarget(sceneEngine, lane)
    actual val stage: SceneStage get() = offscreen.stage
    private var loadedRenderer: SceneRenderer? = null
    actual val renderer: SceneRenderer? get() = loadedRenderer
    actual val isFrameShown: StateFlow<Boolean> get() = offscreen.isFrameShown

    actual suspend fun load(folder: SceneFolder, loadJob: Job): SceneRenderer {
        val loaded = SceneRenderer(offscreen.stage, folder, ImageIoDecoder, loadJob, lane.laneScope, timing)
        loaded.build()
        loadedRenderer = loaded
        timing.markBuilt(System.nanoTime())
        return loaded
    }

    actual fun draw(frameTimeNanos: Long): Boolean {
        val isPresented = offscreen.frame() != null
        if (isPresented) timing.markPresented(System.nanoTime())
        return isPresented
    }

    actual override fun close() {
        loadedRenderer?.close()
        offscreen.close()
    }
}
