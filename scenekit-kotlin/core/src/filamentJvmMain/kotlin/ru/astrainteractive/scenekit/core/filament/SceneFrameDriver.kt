package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.job
import kotlinx.coroutines.launch
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.core.pacing.memory.FramePacer
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import kotlin.time.ComparableTimeMark
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.nanoseconds
import kotlin.time.DurationUnit
import kotlin.time.TimeSource

internal class SceneFrameDriver(
    val target: SceneTarget,
    val executor: SceneLaneExecutor,
    folder: SceneFolder,
    private val pacer: FramePacer,
    private val logger: SceneLogger,
) {
    private val playing = MutableStateFlow(false)
    private val settings = MutableStateFlow(RenderSettings.DEFAULT)
    private val loaded = MutableStateFlow(false)
    private val bindingSpecs = MutableStateFlow<List<BindingSpec>>(emptyList())
    private val visibility = MutableStateFlow(true)
    private val pendingFrameNanos = AtomicLong(NO_FRAME)
    private val displayPeriodNanos = AtomicLong(0L)
    private val vsyncPeriodNanos = AtomicLong(0L)
    private val cappedFrames = AtomicInteger(0)
    private var lastStepFrameTime: Duration? = null
    private var isFramePresented = false
    private val drawTask = Runnable {
        if (!executor.isClosed.value && executor.failure.value == null) {
            try {
                drawPendingFrame()
            } catch (t: Throwable) {
                playing.value = false
                executor.fail(t)
            }
        }
    }

    val lane: RenderLane
        get() = executor.lane
    val isPlaying: StateFlow<Boolean> = playing.asStateFlow()
    val isLoaded: StateFlow<Boolean> = loaded.asStateFlow()
    val renderSettings: StateFlow<RenderSettings> = settings.asStateFlow()
    val isVisible: StateFlow<Boolean> = visibility.asStateFlow()
    val bindings: List<BindingSpec>
        get() = bindingSpecs.value
    val loading: Job = executor.lane.laneScope.launch {
        try {
            val renderer = target.load(folder, coroutineContext.job)
            bindingSpecs.value = renderer.bindingSpecs
            loaded.value = true
            executor.lane.laneScope.launch {
                try {
                    while (renderer.hasDeferredWork) {
                        delay(DEFERRED_IDLE_POLL)
                        if (executor.isClosed.value || executor.failure.value != null) return@launch
                        val isHidden = settings.value.renderOnlyVisible && !visibility.value
                        if (!isFramePresented || isHidden) renderer.buildDeferred(DEFERRED_BUDGET)
                    }
                } catch (t: CancellationException) {
                    throw t
                } catch (t: Throwable) {
                    playing.value = false
                    executor.fail(t)
                }
            }
        } catch (t: CancellationException) {
            throw t
        } catch (t: Throwable) {
            playing.value = false
            executor.fail(t)
        }
    }

    private fun reportLaneStall(
        started: ComparableTimeMark,
        stepped: ComparableTimeMark,
        drawn: ComparableTimeMark,
    ) {
        if (!settings.value.debugLogs) return
        if (drawn - started < LANE_STALL_THRESHOLD) return
        val scene = target.timing.sceneName
        val step = stepped.minus(started).formatMillis()
        val draw = drawn.minus(stepped).formatMillis()
        logger.info(STALL_TAG, "scene=$scene step=${step}ms draw=${draw}ms")
    }

    private fun computeStepSeconds(frameTime: Duration?): Float {
        if (!playing.value) {
            lastStepFrameTime = null
            return 0f
        }
        if (frameTime == null) return 0f
        val previous = lastStepFrameTime
        lastStepFrameTime = frameTime
        if (previous == null) return FIRST_STEP_SECONDS
        return frameTime.minus(previous).toDouble(DurationUnit.SECONDS).toFloat().coerceIn(0f, MAX_STEP_SECONDS)
    }

    private fun drawPendingFrame() {
        val rawFrameTime = pendingFrameNanos.getAndSet(NO_FRAME)
        if (rawFrameTime == NO_FRAME) return
        val frameTime = if (rawFrameTime == SYNTHETIC_FRAME) null else rawFrameTime.nanoseconds
        val renderer = target.renderer ?: return
        val current = settings.value
        val stage = target.stage
        if (current.renderOnlyVisible && !visibility.value) {
            lastStepFrameTime = null
            if (frameTime != null) {
                stage.frameStats.recordUnchanged(frameTime, stage)
            } else {
                stage.frameStats.resetLastDrawn()
            }
            return
        }
        val measuredVsync = vsyncPeriodNanos.get()
        if (measuredVsync > 0L) stage.frameStats.updateVsyncPeriod(measuredVsync.nanoseconds)
        stage.frameStats.recordCapped(cappedFrames.getAndSet(0))
        val started = TimeSource.Monotonic.markNow()
        stage.updateSettings(current)
        renderer.step(computeStepSeconds(frameTime))
        val stepped = TimeSource.Monotonic.markNow()
        if (!stage.isStale) {
            if (frameTime != null) stage.frameStats.recordUnchanged(frameTime, stage)
            reportLaneStall(
                started = started,
                stepped = stepped,
                drawn = stepped,
            )
            if (isFramePresented) renderer.buildDeferred(DEFERRED_BUDGET)
            return
        }
        val isDrawn = target.draw(frameTime ?: Duration.ZERO)
        val drawn = TimeSource.Monotonic.markNow()
        reportLaneStall(
            started = started,
            stepped = stepped,
            drawn = drawn,
        )
        if (isDrawn) {
            stage.setStale(false)
            if (frameTime != null) {
                stage.frameStats.recordFrame(
                    frameTime = frameTime,
                    renderThreadDuration = drawn - started,
                    targetFps = current.targetFps,
                    gpuMetrics = stage,
                )
            }
            isFramePresented = true
            renderer.buildDeferred(DEFERRED_BUDGET)
        } else if (frameTime != null) {
            stage.frameStats.flushWindow(frameTime, stage)
        }
    }

    fun updateSettings(renderSettings: RenderSettings) {
        settings.value = renderSettings
        executor.runOnLane { target.stage.updateSettings(renderSettings) }
    }

    fun updateVisibility(isVisible: Boolean) {
        if (visibility.value == isVisible) return
        visibility.value = isVisible
        if (isVisible && settings.value.renderOnlyVisible) {
            executor.runOnLane {
                lastStepFrameTime = null
                target.stage.frameStats.resetLastDrawn()
                target.stage.setStale(true)
            }
        }
    }

    fun setPlaying(isPlaying: Boolean) {
        playing.value = isPlaying
    }

    fun resetClock() {
        lastStepFrameTime = null
    }

    fun setDisplayRefreshRate(refreshRateHz: Float) {
        val periodNanos = if (refreshRateHz > 0f) NANOS_PER_SECOND.div(refreshRateHz).toLong() else 0L
        displayPeriodNanos.set(periodNanos)
    }

    fun advance(frameTimeNanos: Long) {
        val current = settings.value
        val isHidden = current.renderOnlyVisible && !visibility.value
        val displayPeriod = displayPeriodNanos.get().nanoseconds
        val frameTime = frameTimeNanos.nanoseconds
        val isSkipped = loaded.value && !isHidden && !pacer.shouldDraw(
            frameTime = frameTime,
            targetFps = current.targetFps,
            displayPeriod = displayPeriod,
        )
        if (isSkipped) {
            cappedFrames.incrementAndGet()
            return
        }
        vsyncPeriodNanos.set(pacer.selectPeriod(displayPeriod).inWholeNanoseconds)
        if (pendingFrameNanos.getAndSet(frameTimeNanos) == NO_FRAME) lane.post(drawTask)
    }

    fun computeFrameWait(frameTimeNanos: Long): Duration {
        return pacer.computeWakeOffset(
            frameTime = frameTimeNanos.nanoseconds,
            targetFps = settings.value.targetFps,
            displayPeriod = displayPeriodNanos.get().nanoseconds,
        )
    }

    fun drawWhenLoaded() {
        executor.runOnLaneAfterLoad(loading) {
            if (pendingFrameNanos.getAndSet(SYNTHETIC_FRAME) == NO_FRAME) lane.post(drawTask)
        }
    }

    private companion object {
        const val STALL_TAG = "SceneKitLaneStall"
        const val NO_FRAME = Long.MIN_VALUE
        const val SYNTHETIC_FRAME = Long.MIN_VALUE + 1L
        const val NANOS_PER_SECOND = 1_000_000_000f
        const val FIRST_STEP_SECONDS = 1f / 60f
        const val MAX_STEP_SECONDS = 0.25f
        val LANE_STALL_THRESHOLD = 50.milliseconds
        val DEFERRED_BUDGET = 2.milliseconds
        val DEFERRED_IDLE_POLL = 50.milliseconds
    }
}
