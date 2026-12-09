package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.model.SceneRuntimeConfig
import com.flipperdevices.scenekit.core.runtime.RenderLane

internal expect class SceneTarget(folder: SceneFolder, config: SceneRuntimeConfig, lane: RenderLane) : AutoCloseable {
    val renderer: SceneRenderer
    val stage: SceneStage

    fun draw(frameTimeNanos: Long)

    override fun close()
}
