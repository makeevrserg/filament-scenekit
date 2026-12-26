package ru.astrainteractive.scenekit.tools.firstframe.api

import okio.Path
import ru.astrainteractive.scenekit.core.model.SceneCapture
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageFormat

internal interface FrameImageWriter {
    fun writeImage(
        capture: SceneCapture,
        imageFormat: ImageFormat,
        imagePath: Path
    ): Result<Unit>
}
