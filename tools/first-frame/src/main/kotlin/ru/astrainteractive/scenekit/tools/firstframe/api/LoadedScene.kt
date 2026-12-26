package ru.astrainteractive.scenekit.tools.firstframe.api

import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.core.model.SceneCapture
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageSize

internal interface LoadedScene : AutoCloseable {
    val bindings: List<BindingSpec>

    suspend fun captureFirstFrame(
        imageSize: ImageSize,
        bindingValues: Map<String, BindingValue>
    ): Result<SceneCapture>
}
