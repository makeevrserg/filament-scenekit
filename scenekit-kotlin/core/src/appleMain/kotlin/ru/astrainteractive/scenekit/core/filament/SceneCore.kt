package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFSwapChain
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.filamentapple.skf_stage_render
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

internal class SceneCore(
    val stage: SceneStage,
    private val renderer: SceneRenderer,
) {
    private var isDirty: Boolean = true
    private var lastStepTime: Duration? = null
    private var isClosed: Boolean = false

    var isPlaying: Boolean = false
        set(value) {
            field = value
            isDirty = true
        }

    fun reset() {
        renderer.restart()
        lastStepTime = null
        isDirty = true
    }

    fun resumeDisplay() {
        lastStepTime = null
        isDirty = true
        stage.isStale = true
    }

    fun advance(time: Duration) {
        if (isClosed) return
        if (!isPlaying && !isDirty) {
            lastStepTime = null
            return
        }
        val previous = lastStepTime
        lastStepTime = if (isPlaying) time else null
        val step = when {
            !isPlaying -> Duration.ZERO
            previous == null -> FIRST_FRAME_STEP
            else -> time.minus(previous).coerceIn(Duration.ZERO, MAX_STEP)
        }
        renderer.step(step)
        isDirty = stage.isStale
    }

    fun draw(swapChain: CPointer<SKFSwapChain>, width: Int, height: Int) {
        if (isClosed) return
        stage.setViewport(width, height)
        if (!stage.isStale) return
        val isRendered = skf_stage_render(
            stage.stage,
            swapChain,
            0u,
        )
        if (isRendered) stage.isStale = false
    }

    fun close() {
        if (isClosed) return
        isClosed = true
        renderer.close()
        stage.close()
    }

    fun interface Factory {
        operator fun invoke(path: String): Result<SceneCore>
    }

    private companion object {
        const val FIRST_FRAME_RATE = 60
        val FIRST_FRAME_STEP: Duration = 1.seconds / FIRST_FRAME_RATE
        val MAX_STEP: Duration = 250.milliseconds
    }
}
