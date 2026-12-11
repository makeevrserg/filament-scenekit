package com.flipperdevices.scenekit.core.scene

import com.flipperdevices.scenekit.core.filament.SceneCapturer
import com.flipperdevices.scenekit.core.filament.SceneRenderer
import com.flipperdevices.scenekit.core.filament.SceneTarget
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.model.BindingValue
import com.flipperdevices.scenekit.core.model.FrameStats
import com.flipperdevices.scenekit.core.model.FrameTotals
import com.flipperdevices.scenekit.core.model.RenderSettings
import com.flipperdevices.scenekit.core.model.SceneCapture
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.flipperdevices.scenekit.core.stats.FramePacer
import com.flipperdevices.scenekit.core.stats.formatNanosAsMillis
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import kotlin.coroutines.cancellation.CancellationException
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.nanoseconds
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.job
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

public class SceneKitScene internal constructor(
    internal val target: SceneTarget,
    internal val lane: RenderLane,
    folder: SceneFolder,
) : AutoCloseable {
    private val playing = MutableStateFlow(false)
    private val settings = MutableStateFlow(RenderSettings())
    private val pendingFrame = AtomicLong(NO_FRAME)
    private val pacer = FramePacer()
    private val displayPeriodNanos = AtomicLong(0L)
    private val vsyncPeriodNanos = AtomicLong(0L)
    private val cappedFrames = AtomicInteger(0)
    private val failureState = MutableStateFlow<Throwable?>(null)
    private val closed = MutableStateFlow(false)
    private val loaded = MutableStateFlow(false)
    private val bindingSpecs = MutableStateFlow<List<BindingSpec>>(emptyList())
    private val visibility = MutableStateFlow(true)
    private var lastStepNanos = 0L
    private var isFramePresented = false
    private val captureLock = Mutex()
    private var capturer: SceneCapturer? = null
    private val drawTask = Runnable {
        if (!closed.value && failureState.value == null) runCatching(::drawPendingFrame).onFailure(::fail)
    }

    public val isPlaying: StateFlow<Boolean> = playing.asStateFlow()

    public val isClosed: StateFlow<Boolean> = closed.asStateFlow()

    public val frameStats: StateFlow<FrameStats?> = target.stage.frameStats.stats

    public val frameTotals: StateFlow<FrameTotals> = target.stage.frameStats.totals

    public val failure: StateFlow<Throwable?> = failureState.asStateFlow()

    public val isFrameShown: StateFlow<Boolean> = target.isFrameShown

    public val isLoaded: StateFlow<Boolean> = loaded.asStateFlow()

    public val areProgramsCompiled: StateFlow<Boolean> = target.timing.areProgramsCompiled

    public val bindings: List<BindingSpec> get() = bindingSpecs.value

    public val renderSettings: StateFlow<RenderSettings> = settings.asStateFlow()

    public val isVisible: StateFlow<Boolean> = visibility.asStateFlow()

    internal val loading: Job = lane.laneScope.launch { loadOnLane(folder, coroutineContext.job) }

    public fun setRenderSettings(renderSettings: RenderSettings) {
        settings.value = renderSettings
        runOnLane { target.stage.updateSettings(renderSettings) }
    }

    public fun setVisible(isVisible: Boolean) {
        if (visibility.value == isVisible) return
        visibility.value = isVisible
        if (isVisible && settings.value.renderOnlyVisible) runOnLane(::showAfterHidden)
    }

    public fun play() {
        playing.value = true
    }

    public fun pause() {
        playing.value = false
    }

    public fun reset() {
        runOnLaneAfterLoad {
            target.renderer?.restart()
            lastStepNanos = 0L
        }
    }

    public fun setBinding(name: String, value: BindingValue) {
        runOnLaneAfterLoad { target.renderer?.setBinding(name, value) }
    }

    public fun fire(name: String) {
        runOnLaneAfterLoad { target.renderer?.fire(name) }
    }

    public fun setDisplayRefreshRate(refreshRateHz: Float) {
        displayPeriodNanos.set(if (refreshRateHz > 0f) (NANOS_PER_SECOND / refreshRateHz).toLong() else 0L)
    }

    public fun advance(frameTimeNanos: Long) {
        val current = settings.value
        val isHidden = current.renderOnlyVisible && !visibility.value
        val displayPeriod = displayPeriodNanos.get()
        if (loaded.value && !isHidden && !pacer.shouldDraw(frameTimeNanos, current.targetFps, displayPeriod)) {
            cappedFrames.incrementAndGet()
            return
        }
        vsyncPeriodNanos.set(pacer.selectPeriod(displayPeriod))
        if (pendingFrame.getAndSet(frameTimeNanos) == NO_FRAME) lane.post(drawTask)
    }

    public fun computeFrameWait(frameTimeNanos: Long): Duration {
        val wakeTime = pacer.computeWakeTime(frameTimeNanos, settings.value.targetFps, displayPeriodNanos.get())
        val untilWake = minOf(wakeTime - System.nanoTime(), wakeTime - frameTimeNanos)
        return untilWake.coerceAtLeast(0L).nanoseconds
    }

    public suspend fun captureFrame(maxPixels: Int = Int.MAX_VALUE): SceneCapture? {
        loading.join()
        return captureLock.withLock {
            withContext(lane.dispatcher) { captureOnLane(maxPixels) }
        }
    }

    override fun close() {
        loading.cancel()
        lane.laneScope.launch {
            loading.join()
            closeOnLane()
        }
    }

    internal suspend fun awaitLoaded() {
        loading.join()
        failureState.value?.let { failure -> throw failure }
        check(loaded.value) { "The scene load stopped before the scene was built" }
    }

    internal fun drawWhenLoaded() {
        runOnLaneAfterLoad {
            if (pendingFrame.getAndSet(System.nanoTime()) == NO_FRAME) lane.post(drawTask)
        }
    }

    internal fun runOnLane(block: () -> Unit) {
        lane.laneScope.launch {
            if (closed.value || failureState.value != null) return@launch
            runCatching(block).onFailure(::fail)
        }
    }

    internal fun runOnLaneEvenClosed(block: () -> Unit): Job {
        return lane.laneScope.launch { runCatching(block).onFailure(::fail) }
    }

    private fun runOnLaneAfterLoad(block: () -> Unit) {
        lane.laneScope.launch {
            loading.join()
            if (closed.value || failureState.value != null) return@launch
            runCatching(block).onFailure(::fail)
        }
    }

    private suspend fun loadOnLane(folder: SceneFolder, loadJob: Job) {
        try {
            val renderer = target.load(folder, loadJob)
            bindingSpecs.value = renderer.bindingSpecs
            loaded.value = true
            lane.laneScope.launch { buildDeferredWhenFramesStop(renderer) }
        } catch (cancellation: CancellationException) {
            throw cancellation
        } catch (t: Throwable) {
            fail(t)
        }
    }

    private fun fail(throwable: Throwable) {
        failureState.value = throwable
        playing.value = false
    }

    private suspend fun captureOnLane(maxPixels: Int): SceneCapture? {
        if (closed.value || failureState.value != null || !loaded.value) return null
        return try {
            val current = capturer ?: SceneCapturer(target.stage, lane).also { created -> capturer = created }
            current.capture(maxPixels)
        } catch (cancellation: CancellationException) {
            throw cancellation
        } catch (t: Throwable) {
            println("SceneKit capture failed: $t")
            null
        }
    }

    private fun closeOnLane() {
        if (closed.value) return
        closed.value = true
        playing.value = false
        capturer?.let { current -> runCatching(current::close).onFailure(::fail) }
        capturer = null
        runCatching(target::close).onFailure(::fail)
    }

    private fun drawPendingFrame() {
        val frameTimeNanos = pendingFrame.getAndSet(NO_FRAME)
        if (frameTimeNanos == NO_FRAME) return
        val renderer = target.renderer ?: return
        val current = settings.value
        val stage = target.stage
        if (current.renderOnlyVisible && !visibility.value) {
            restartFrameClock(frameTimeNanos)
            return
        }
        stage.frameStats.vsyncNanos = vsyncPeriodNanos.get()
        stage.frameStats.capped(cappedFrames.getAndSet(0))
        val started = System.nanoTime()
        stage.updateSettings(current)
        val isRunning = playing.value
        val previous = lastStepNanos
        lastStepNanos = if (isRunning) frameTimeNanos else 0L
        val stepSeconds = when {
            !isRunning -> 0f
            previous == 0L -> FIRST_STEP_SECONDS
            else -> ((frameTimeNanos - previous) / NANOS_PER_SECOND).coerceIn(0f, MAX_STEP_SECONDS)
        }
        renderer.step(stepSeconds)
        val stepped = System.nanoTime()
        if (!stage.isStale) {
            stage.frameStats.unchanged(frameTimeNanos)
            reportLaneStall(started, stepped, stepped)
            if (isFramePresented) renderer.buildDeferred(DEFERRED_BUDGET_NANOS)
            return
        }
        val isDrawn = target.draw(frameTimeNanos)
        val drawn = System.nanoTime()
        reportLaneStall(started, stepped, drawn)
        if (isDrawn) {
            stage.markPresented()
            stage.frameStats.frame(frameTimeNanos, drawn - started, current.targetFps)
            isFramePresented = true
            renderer.buildDeferred(DEFERRED_BUDGET_NANOS)
        } else {
            stage.frameStats.closeWindow(frameTimeNanos)
        }
    }

    private suspend fun buildDeferredWhenFramesStop(renderer: SceneRenderer) {
        while (renderer.hasDeferredWork) {
            delay(DEFERRED_IDLE_POLL)
            if (closed.value || failureState.value != null) return
            val isHidden = settings.value.renderOnlyVisible && !visibility.value
            if (!isFramePresented || isHidden) renderer.buildDeferred(DEFERRED_BUDGET_NANOS)
        }
    }

    private fun reportLaneStall(startedNanos: Long, steppedNanos: Long, drawnNanos: Long) {
        if (!settings.value.debugLogs) return
        if (drawnNanos - startedNanos < LANE_STALL_NANOS) return
        val scene = target.timing.sceneName
        val step = formatNanosAsMillis(steppedNanos - startedNanos)
        val draw = formatNanosAsMillis(drawnNanos - steppedNanos)
        println("SceneKitLaneStall scene=$scene step=${step}ms draw=${draw}ms")
    }

    private fun restartFrameClock(frameTimeNanos: Long) {
        lastStepNanos = 0L
        target.stage.frameStats.unchanged(frameTimeNanos)
    }

    private fun showAfterHidden() {
        restartFrameClock(System.nanoTime())
        target.stage.markStale()
    }

    private companion object {
        const val NO_FRAME = Long.MIN_VALUE
        const val NANOS_PER_SECOND = 1_000_000_000f
        const val FIRST_STEP_SECONDS = 1f / 60f
        const val MAX_STEP_SECONDS = 0.25f
        const val LANE_STALL_NANOS = 50_000_000L
        const val DEFERRED_BUDGET_NANOS = 2_000_000L
        val DEFERRED_IDLE_POLL = 50.milliseconds
    }
}
