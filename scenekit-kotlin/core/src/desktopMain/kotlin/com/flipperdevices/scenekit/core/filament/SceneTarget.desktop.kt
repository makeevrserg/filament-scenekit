package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.image.ImageIoDecoder
import com.flipperdevices.scenekit.core.model.SceneRuntimeConfig
import com.flipperdevices.scenekit.core.runtime.RenderLane

internal actual class SceneTarget actual constructor(
    folder: SceneFolder,
    config: SceneRuntimeConfig,
    lane: RenderLane,
) : AutoCloseable {
    val offscreen = OffscreenTarget(config, lane)
    actual val stage: SceneStage get() = offscreen.stage
    actual val renderer = SceneRenderer(offscreen.stage, folder, ImageIoDecoder)

    actual fun draw(frameTimeNanos: Long) {
        offscreen.frame()
    }

    actual override fun close() {
        renderer.close()
        offscreen.close()
    }
}
