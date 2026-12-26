package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.withContext
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.geometry.model.CaptureSize
import ru.astrainteractive.scenekit.core.geometry.model.ViewCamera
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.core.model.SceneLoadError
import ru.astrainteractive.scenekit.core.model.SceneRenderError
import java.nio.ByteBuffer
import kotlin.time.Duration.Companion.milliseconds

public class SteppedScene internal constructor(
    private val lane: RenderLane,
    private val stage: SceneStage,
    private val renderer: SceneRenderer,
    private val frameReader: SceneFrameReader,
) {
    private var loadFailure: SceneLoadError? = null
    private var isClosed = false

    private suspend fun runOnLane(block: () -> Unit) {
        withContext(lane.dispatcher) {
            if (isClosed) throw SceneRenderError("the scene is closed", null)
            block.invoke()
        }
    }

    private suspend fun runLoadingOnLane(block: () -> Unit) {
        runOnLane {
            loadFailure?.let { t -> throw t }
            try {
                block.invoke()
            } catch (t: SceneLoadError) {
                loadFailure = t
                throw t
            }
        }
    }

    public suspend fun setBinding(name: String, value: BindingValue) {
        runOnLane { renderer.applyBinding(name, value) }
    }

    public suspend fun fire(name: String) {
        runOnLane { renderer.applyTrigger(name) }
    }

    public suspend fun setViewCamera(camera: ViewCamera) {
        runOnLane { stage.setViewCamera(camera) }
    }

    public suspend fun step(seconds: Float) {
        require(seconds.isFinite() && seconds >= 0f) { "a step of $seconds seconds is not possible" }
        runLoadingOnLane { renderer.step(seconds) }
    }

    public suspend fun render(
        width: Int,
        height: Int,
        pixels: ByteBuffer,
    ) {
        runLoadingOnLane {
            frameReader.readFrame(CaptureSize(width = width, height = height), pixels)
            renderer.buildDeferred(DEFERRED_BUDGET)
        }
    }

    public suspend fun close() {
        withContext(NonCancellable + lane.dispatcher) {
            if (isClosed) return@withContext
            isClosed = true
            renderer.close()
            frameReader.close()
            stage.close()
        }
    }

    internal fun interface Factory {
        suspend operator fun invoke(engine: SceneEngine, folder: SceneFolder): SteppedScene
    }

    private companion object {
        val DEFERRED_BUDGET = 2.milliseconds
    }
}
