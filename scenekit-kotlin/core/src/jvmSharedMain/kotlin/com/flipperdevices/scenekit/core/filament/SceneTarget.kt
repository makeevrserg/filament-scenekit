package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder

internal expect class SceneTarget(folder: SceneFolder) : AutoCloseable {
    val renderer: SceneRenderer
    val stage: SceneStage

    fun draw(frameTimeNanos: Long)

    override fun close()
}
