package com.flipperdevices.scenekit.core.scene

import com.flipperdevices.scenekit.core.filament.SceneTarget
import com.flipperdevices.scenekit.core.filament.ensureFilamentNatives
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.model.BindingValue
import com.flipperdevices.scenekit.core.model.FrameStats
import com.flipperdevices.scenekit.core.model.FrameTotals
import com.flipperdevices.scenekit.core.model.RenderSettings
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow


public class SceneKitScene(folder: SceneFolder) : AutoCloseable {
    internal val target: SceneTarget = run {
        ensureFilamentNatives()
        SceneTarget(folder)
    }
    private val playing = MutableStateFlow(false)
    private var lastStepNanos = 0L

    public val isPlaying: StateFlow<Boolean> = playing.asStateFlow()

    public val frameStats: StateFlow<FrameStats?> = target.stage.frameStats.stats

    public fun frameTotals(): FrameTotals = target.stage.frameStats.totals()

    public val bindings: List<BindingSpec> get() = target.renderer.bindingSpecs

    private val settings = MutableStateFlow(RenderSettings())

    public val renderSettings: StateFlow<RenderSettings> = settings.asStateFlow()

    public fun setRenderSettings(renderSettings: RenderSettings) {
        settings.value = renderSettings
    }

    public fun play() {
        playing.value = true
    }

    public fun pause() {
        playing.value = false
        lastStepNanos = 0L
    }

    public fun reset() {
        target.renderer.restart()
        lastStepNanos = 0L
    }

    public fun setBinding(name: String, value: BindingValue) {
        target.renderer.setBinding(name, value)
    }

    public fun fire(name: String) {
        target.renderer.fire(name)
    }

    public fun advance(frameTimeNanos: Long) {
        val current = settings.value
        val stage = target.stage
        if (!stage.pacer.shouldDraw(frameTimeNanos, current.targetFps)) return
        val started = System.nanoTime()
        stage.settings = current
        val previous = lastStepNanos
        val isRunning = playing.value
        val stepSeconds = when {
            !isRunning -> 0f
            previous == 0L -> FIRST_STEP_SECONDS
            else -> ((frameTimeNanos - previous) / NANOS_PER_SECOND).coerceIn(0f, MAX_STEP_SECONDS)
        }
        if (isRunning) lastStepNanos = frameTimeNanos
        target.renderer.step(stepSeconds)
        target.draw(frameTimeNanos)
        stage.pacer.drawn(frameTimeNanos, System.nanoTime() - started, current.targetFps)
    }

    override fun close() {
        playing.value = false
        target.close()
    }

    private companion object {
        const val NANOS_PER_SECOND = 1_000_000_000f
        const val FIRST_STEP_SECONDS = 1f / 60f
        const val MAX_STEP_SECONDS = 0.25f
    }
}
