package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.image.ImageIoDecoder

internal actual class SceneTarget actual constructor(folder: SceneFolder) : AutoCloseable {
    val offscreen = OffscreenTarget()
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
