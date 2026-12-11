package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.flipperdevices.scenekit.core.stats.LoadTiming
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.StateFlow

internal expect class SceneTarget(sceneEngine: SceneEngine, lane: RenderLane) : AutoCloseable {
    val renderer: SceneRenderer?
    val stage: SceneStage
    val isFrameShown: StateFlow<Boolean>
    val timing: LoadTiming

    suspend fun load(folder: SceneFolder, loadJob: Job): SceneRenderer

    fun draw(frameTimeNanos: Long): Boolean

    override fun close()
}
