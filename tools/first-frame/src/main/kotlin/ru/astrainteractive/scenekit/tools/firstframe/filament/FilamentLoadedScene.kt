package ru.astrainteractive.scenekit.tools.firstframe.filament

import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.filament.resize
import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.core.model.SceneCapture
import ru.astrainteractive.scenekit.tools.firstframe.api.LoadedScene
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameRenderError
import ru.astrainteractive.scenekit.tools.firstframe.model.ImageSize

internal class FilamentLoadedScene(private val scene: SceneKitScene) : LoadedScene {
    override val bindings: List<BindingSpec>
        get() = scene.bindings

    override suspend fun captureFirstFrame(
        imageSize: ImageSize,
        bindingValues: Map<String, BindingValue>
    ): Result<SceneCapture> {
        scene.resize(imageSize.width, imageSize.height)
        scene.setBindings(bindingValues)
        scene.advance(FIRST_FRAME_NANOS)
        combine(scene.areProgramsCompiled, scene.failure) { areCompiled, failure -> areCompiled || failure != null }
            .first { isSettled -> isSettled }
        val capture = scene.captureFrame()
        if (capture != null) return Result.success(capture)
        val failure = scene.failure.value
        val reason = failure?.message ?: "the frame capture returned no picture"
        return Result.failure(FirstFrameRenderError("Could not render the scene: $reason", failure))
    }

    override fun close() {
        scene.close()
    }

    private companion object {
        const val FIRST_FRAME_NANOS = 0L
    }
}
