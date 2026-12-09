package com.flipperdevices.scenekit.core.scene

import com.flipperdevices.scenekit.core.filament.SceneTarget
import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.model.BindingValue
import com.flipperdevices.scenekit.core.model.FrameStats
import com.flipperdevices.scenekit.core.model.FrameTotals
import com.flipperdevices.scenekit.core.model.RenderSettings
import com.flipperdevices.scenekit.core.runtime.RenderLane
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.getAndUpdate
import kotlinx.coroutines.launch

public class SceneKitScene internal constructor(
    internal val target: SceneTarget,
    private val lane: RenderLane,
) : AutoCloseable {
    private val playing = MutableStateFlow(false)
    private val settings = MutableStateFlow(RenderSettings())
    private val pendingFrame = MutableStateFlow<Long?>(null)
    private val failureState = MutableStateFlow<Throwable?>(null)
    private var lastStepNanos = 0L
    private var isClosed = false

    public val isPlaying: StateFlow<Boolean> = playing.asStateFlow()

    public val frameStats: StateFlow<FrameStats?> = target.stage.frameStats.stats

    public val frameTotals: StateFlow<FrameTotals> = target.stage.frameStats.totals

    public val failure: StateFlow<Throwable?> = failureState.asStateFlow()

    public val bindings: List<BindingSpec> = target.renderer.bindingSpecs

    public val renderSettings: StateFlow<RenderSettings> = settings.asStateFlow()

    public fun setRenderSettings(renderSettings: RenderSettings) {
        settings.value = renderSettings
    }

    public fun play() {
        playing.value = true
    }

    public fun pause() {
        playing.value = false
    }

    public fun reset() {
        runOnLane {
            target.renderer.restart()
            lastStepNanos = 0L
        }
    }

    public fun setBinding(name: String, value: BindingValue) {
        runOnLane { target.renderer.setBinding(name, value) }
    }

    public fun fire(name: String) {
        runOnLane { target.renderer.fire(name) }
    }

    public fun advance(frameTimeNanos: Long) {
        val queued = pendingFrame.getAndUpdate { _ -> frameTimeNanos }
        if (queued == null) runOnLane(::drawPendingFrame)
    }

    override fun close() {
        lane.laneScope.launch { closeOnLane() }
    }

    internal fun runOnLane(block: () -> Unit) {
        lane.laneScope.launch {
            if (isClosed || failureState.value != null) return@launch
            runCatching(block).onFailure(::fail)
        }
    }

    internal fun runOnLaneEvenClosed(block: () -> Unit) {
        lane.laneScope.launch { runCatching(block).onFailure(::fail) }
    }

    private fun fail(throwable: Throwable) {
        failureState.value = throwable
        playing.value = false
    }

    private fun closeOnLane() {
        if (isClosed) return
        isClosed = true
        playing.value = false
        runCatching(target::close).onFailure(::fail)
        lane.release()
    }

    private fun drawPendingFrame() {
        val frameTimeNanos = pendingFrame.getAndUpdate { _ -> null } ?: return
        val current = settings.value
        val stage = target.stage
        if (!stage.pacer.shouldDraw(frameTimeNanos, current.targetFps)) return
        val started = System.nanoTime()
        stage.settings = current
        val isRunning = playing.value
        val previous = lastStepNanos
        lastStepNanos = if (isRunning) frameTimeNanos else 0L
        val stepSeconds = when {
            !isRunning -> 0f
            previous == 0L -> FIRST_STEP_SECONDS
            else -> ((frameTimeNanos - previous) / NANOS_PER_SECOND).coerceIn(0f, MAX_STEP_SECONDS)
        }
        target.renderer.step(stepSeconds)
        target.draw(frameTimeNanos)
        stage.pacer.drawn(frameTimeNanos, System.nanoTime() - started, current.targetFps)
    }

    private companion object {
        const val NANOS_PER_SECOND = 1_000_000_000f
        const val FIRST_STEP_SECONDS = 1f / 60f
        const val MAX_STEP_SECONDS = 0.25f
    }
}
