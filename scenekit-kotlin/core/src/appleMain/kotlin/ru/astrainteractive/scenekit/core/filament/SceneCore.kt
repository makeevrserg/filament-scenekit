package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFSwapChain
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.filamentapple.skf_stage_render

internal class SceneCore(folder: SceneFolder) {
    val stage: SceneStage = SceneStage(SceneKitRuntime.engine)
    private val renderer: SceneRenderer = try {
        SceneRenderer(stage, folder)
    } catch (exception: Exception) {
        stage.close()
        throw exception
    }
    var isPlaying: Boolean = false
        set(value) {
            field = value
            isDirty = true
        }
    private var isDirty: Boolean = true
    private var lastStepTime: Double = 0.0
    private var isClosed: Boolean = false

    fun reset() {
        renderer.restart()
        lastStepTime = 0.0
        isDirty = true
    }

    fun resumeDisplay() {
        lastStepTime = 0.0
        isDirty = true
        stage.isStale = true
    }

    fun advance(time: Double) {
        if (isClosed) return
        if (!isPlaying && !isDirty) {
            lastStepTime = 0.0
            return
        }
        val previous = lastStepTime
        lastStepTime = if (isPlaying) time else 0.0
        val step = when {
            !isPlaying -> 0f
            previous == 0.0 -> 1f / FIRST_FRAME_RATE
            else -> (time - previous).coerceIn(0.0, MAX_STEP_SECONDS).toFloat()
        }
        renderer.step(step)
        isDirty = stage.isStale
    }

    fun draw(swapChain: CPointer<SKFSwapChain>, width: Int, height: Int) {
        if (isClosed) return
        stage.setViewport(width, height)
        if (stage.isStale && skf_stage_render(stage.stage, swapChain, 0u)) stage.isStale = false
    }

    fun close() {
        if (isClosed) return
        isClosed = true
        renderer.close()
        stage.close()
    }

    private companion object {
        const val FIRST_FRAME_RATE = 60f
        const val MAX_STEP_SECONDS = 0.25
    }
}
