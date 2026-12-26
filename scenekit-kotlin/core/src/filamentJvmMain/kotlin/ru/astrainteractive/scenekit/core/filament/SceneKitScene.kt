package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.core.model.SceneCapture
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.FrameStats
import ru.astrainteractive.scenekit.core.pacing.model.FrameTotals
import java.util.concurrent.atomic.AtomicReference
import kotlin.time.Duration

public class SceneKitScene internal constructor(
    internal val driver: SceneFrameDriver,
    private val capturerFactory: SceneCapturer.Factory,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val captureLock = Mutex()
    private val slotLock = Any()
    private val requestedSlot = AtomicReference("")
    private var capturer: SceneCapturer? = null

    internal val target: SceneTarget
        get() = driver.target

    internal val lane: RenderLane
        get() = driver.lane

    public val isPlaying: StateFlow<Boolean> = driver.isPlaying

    public val isClosed: StateFlow<Boolean> = driver.executor.isClosed

    public val frameStats: StateFlow<FrameStats?> = driver.target.stage.frameStats.stats

    public val frameTotals: StateFlow<FrameTotals> = driver.target.stage.frameStats.totals

    public val failure: StateFlow<Throwable?> = driver.executor.failure

    public val isFrameShown: StateFlow<Boolean> = driver.target.isFrameShown

    public val isLoaded: StateFlow<Boolean> = driver.isLoaded

    public val areProgramsCompiled: StateFlow<Boolean> = driver.target.timing.areProgramsCompiled

    public val bindings: List<BindingSpec>
        get() = driver.bindings

    public val renderSettings: StateFlow<RenderSettings> = driver.renderSettings

    public val isVisible: StateFlow<Boolean> = driver.isVisible

    public val activeSlotId: String
        get() = requestedSlot.get()

    public fun setRenderSettings(renderSettings: RenderSettings) {
        driver.updateSettings(renderSettings)
    }

    public fun setVisible(isVisible: Boolean) {
        driver.updateVisibility(isVisible)
    }

    public fun setPlaying(isPlaying: Boolean) {
        driver.setPlaying(isPlaying)
    }

    public fun reset() {
        driver.executor.runOnLaneAfterLoad(driver.loading) {
            driver.target.renderer?.restart()
            driver.resetClock()
            driver.markDirty()
        }
    }

    public fun selectSlot(slotId: String) {
        synchronized(slotLock) {
            if (requestedSlot.get() == slotId) return
            requestedSlot.set(slotId)
            val generation = driver.target.beginContentChange()
            driver.executor.runOnLaneAfterLoad(driver.loading) {
                driver.target.renderer?.selectSlot(slotId)
                driver.target.onContentApplied(generation)
                driver.resetClock()
                driver.scheduleRender()
            }
        }
    }

    public fun dropSlot(slotId: String) {
        synchronized(slotLock) {
            if (requestedSlot.get() == slotId) {
                val generation = driver.target.beginContentChange()
                driver.executor.runOnLaneAfterLoad(driver.loading) {
                    driver.target.renderer?.dropSlot(slotId)
                    driver.target.onContentApplied(generation)
                    driver.resetClock()
                    driver.scheduleRender()
                }
                return
            }
            driver.executor.runOnLaneAfterLoad(driver.loading) {
                driver.target.renderer?.dropSlot(slotId)
            }
        }
    }

    public fun setBinding(name: String, value: BindingValue) {
        driver.executor.runOnLaneAfterLoad(driver.loading) {
            driver.target.renderer?.setBinding(name, value)
            driver.markDirty()
        }
    }

    public fun setBindings(bindings: Map<String, BindingValue>) {
        if (bindings.isEmpty()) return
        driver.executor.runOnLaneAfterLoad(driver.loading) {
            driver.target.renderer?.setBindings(bindings)
            driver.markDirty()
        }
    }

    public fun setDisplayRefreshRate(refreshRateHz: Float) {
        driver.setDisplayRefreshRate(refreshRateHz)
    }

    public fun advance(frameTimeNanos: Long) {
        driver.advance(frameTimeNanos)
    }

    public fun computeFrameWait(frameTimeNanos: Long): Duration = driver.computeFrameWait(frameTimeNanos)

    public suspend fun captureFrame(maxPixels: Int = Int.MAX_VALUE): SceneCapture? {
        driver.loading.join()
        return captureLock.withLock {
            withContext(driver.lane.dispatcher) {
                val isClosed = driver.executor.isClosed.value
                val hasFailed = driver.executor.failure.value != null
                if (isClosed || hasFailed || !driver.isLoaded.value) return@withContext null
                try {
                    val current = capturer ?: capturerFactory.invoke(driver.target.stage)
                        .also { created -> capturer = created }
                    current.capture(maxPixels)
                } catch (t: CancellationException) {
                    throw t
                } catch (t: Throwable) {
                    logger.warn(LOG_TAG, "SceneKit capture failed", t)
                    null
                }
            }
        }
    }

    override fun close() {
        driver.loading.cancel()
        driver.lane.laneScope.launch {
            driver.loading.join()
            if (!driver.executor.markClosed()) return@launch
            driver.setPlaying(false)
            try {
                capturer?.close()
                capturer = null
            } catch (t: Throwable) {
                driver.executor.fail(t)
            }
            try {
                driver.target.close()
            } catch (t: Throwable) {
                driver.executor.fail(t)
            }
        }
    }

    internal fun interface Factory {
        operator fun invoke(
            engine: SceneEngine,
            folder: SceneFolder,
            timing: LoadTiming,
            preloadedCore: PreloadedCoreHandle,
        ): SceneKitScene
    }

    private companion object {
        const val LOG_TAG = "SceneKitCapture"
    }
}
