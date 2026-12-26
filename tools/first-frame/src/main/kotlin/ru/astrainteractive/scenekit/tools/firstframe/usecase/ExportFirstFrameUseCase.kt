package ru.astrainteractive.scenekit.tools.firstframe.usecase

import ru.astrainteractive.scenekit.tools.firstframe.api.FrameImageWriter
import ru.astrainteractive.scenekit.tools.firstframe.api.SceneLoader
import ru.astrainteractive.scenekit.tools.firstframe.model.ExportFirstFrameResult
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameRequest
import ru.astrainteractive.scenekit.tools.firstframe.util.resolveBindingValues

internal class ExportFirstFrameUseCase(
    private val sceneLoader: SceneLoader,
    private val frameImageWriter: FrameImageWriter
) {
    suspend operator fun invoke(request: FirstFrameRequest): ExportFirstFrameResult {
        val loadedScene = sceneLoader.loadScene(request.scenePath)
            .getOrElse { t -> return ExportFirstFrameResult.Failed(t) }
        val capture = loadedScene.use { scene ->
            val bindingValues = resolveBindingValues(scene.bindings, request.rawBindings)
                .getOrElse { t -> return ExportFirstFrameResult.InvalidBindings(t) }
            scene.captureFirstFrame(request.imageSize, bindingValues)
                .getOrElse { t -> return ExportFirstFrameResult.Failed(t) }
        }
        return frameImageWriter
            .writeImage(
                capture = capture,
                imageFormat = request.imageFormat,
                imagePath = request.imagePath
            )
            .fold(
                onSuccess = { ExportFirstFrameResult.Exported },
                onFailure = ExportFirstFrameResult::Failed
            )
    }
}
