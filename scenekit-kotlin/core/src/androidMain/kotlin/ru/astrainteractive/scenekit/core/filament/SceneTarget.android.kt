package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import android.os.SystemClock
import com.google.android.filament.Fence
import com.google.android.filament.SwapChain
import com.google.android.filament.Viewport
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.core.pacing.memory.FrameStatsCollector
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import ru.astrainteractive.scenekit.core.util.computeCenteredViewport
import kotlin.math.roundToInt
import kotlin.time.ComparableTimeMark
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.TimeSource

internal actual class SceneTarget actual constructor(
    sceneEngine: SceneEngine,
    private val lane: RenderLane,
    actual val timing: LoadTiming,
    frameStats: FrameStatsCollector,
    settingsApplierFactory: RenderSettingsApplier.Factory,
    private val rendererFactory: SceneRenderer.Factory,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val engine = sceneEngine.engine
    private val retiringQueue = sceneEngine.outputRetirer.queue
    private val frameShown = MutableStateFlow(false)
    private val latestViewAttachmentState = MutableStateFlow(0)
    private val generationLock = Any()
    private val reportedScale = FloatArray(2)
    private var requestedContentGeneration = 0L
    private var appliedContentGeneration = 0L
    private var loadedRenderer: SceneRenderer? = null
    private var boundOutput: BoundOutput? = null
    private var firstFrameFence: Fence? = null
    private var firstFrameFenceJob: Job? = null

    actual val stage: SceneStage = SceneStage(
        sceneEngine = sceneEngine,
        frameStats = frameStats,
        settingsApplierFactory = settingsApplierFactory,
        scalesInView = true,
    )
    actual val renderer: SceneRenderer?
        get() = loadedRenderer
    actual val isFrameShown: StateFlow<Boolean> = frameShown.asStateFlow()
    actual val hasPendingContentChange: Boolean
        get() = synchronized(generationLock) { appliedContentGeneration != requestedContentGeneration }
    val latestViewAttachment: Int
        get() = latestViewAttachmentState.value

    private fun clearFirstFrameFence() {
        firstFrameFenceJob?.cancel()
        firstFrameFenceJob = null
        val fence = firstFrameFence
        firstFrameFence = null
        if (fence != null) engine.destroyFence(fence)
    }

    private fun trackFirstFrameCommit(swapChain: SwapChain) {
        clearFirstFrameFence()
        val fence = engine.createFence()
        engine.flush()
        firstFrameFence = fence
        firstFrameFenceJob = lane.laneScope.launch {
            while (boundOutput?.swapChain === swapChain) {
                if (fence.wait(Fence.Mode.FLUSH, 0L) != Fence.FenceStatus.TIMEOUT_EXPIRED) {
                    clearFirstFrameFence()
                    onFirstFrameCommitted(swapChain)
                    return@launch
                }
                delay(FIRST_FRAME_FENCE_POLL)
            }
            clearFirstFrameFence()
        }
    }

    private fun onFirstFrameCommitted(swapChain: SwapChain) {
        if (hasPendingContentChange) return
        val current = boundOutput ?: return
        if (current.swapChain !== swapChain || current.isFirstFrameCommitted) return
        val committed = current.copy(isFirstFrameCommitted = true)
        boundOutput = committed
        val pending = committed.pendingTextureUpdate ?: return
        markFrameShown(
            shownAt = pending.shownAt,
            attachment = pending.attachment,
            textureTimestampNanos = pending.timestampNanos,
        )
    }

    private fun isFreshTextureTimestamp(
        bound: BoundOutput,
        timestampNanos: Long,
        nowMonoNanos: Long,
        nowBootNanos: Long,
    ): Boolean {
        val isMonoDomain = timestampNanos > 0L &&
            timestampNanos <= nowMonoNanos &&
            nowMonoNanos - timestampNanos <= CLOCK_MATCH_WINDOW_NANOS
        if (isMonoDomain) return timestampNanos >= bound.boundMonoNanos
        val isBootDomain = timestampNanos > 0L &&
            timestampNanos <= nowBootNanos &&
            nowBootNanos - timestampNanos <= CLOCK_MATCH_WINDOW_NANOS
        if (isBootDomain) return timestampNanos >= bound.boundBootNanos
        return bound.initialTextureTimestampNanos == 0L || timestampNanos != bound.initialTextureTimestampNanos
    }

    private fun unbindCurrentOutput() {
        clearFirstFrameFence()
        val previous = boundOutput
        boundOutput = null
        frameShown.value = false
        if (previous == null) return
        val window = engine.destroySwapChainKeepingWindow(previous.swapChain)
        when (val output = previous.output) {
            is SceneOutput.Holder -> {
                engine.flushAndWait()
                window?.close()
                output.release()
            }
            is SceneOutput.Texture -> retiringQueue.retire(window, output)
        }
    }

    actual suspend fun load(
        folder: SceneFolder,
        loadJob: Job,
        preloadedCore: PreloadedCoreHandle,
    ): SceneRenderer {
        return try {
            val loaded = rendererFactory.invoke(
                stage = stage,
                folder = folder,
                loadJob = loadJob,
                timing = timing,
                preloadedCore = preloadedCore,
            )
            loaded.build()
            loadedRenderer = loaded
            timing.recordMilestone(LoadMilestone.BUILT, TimeSource.Monotonic.markNow())
            loaded
        } catch (t: Throwable) {
            folder.releaseCache()
            throw t
        }
    }

    fun attachView(attachment: Int) {
        latestViewAttachmentState.value = attachment
        frameShown.value = false
    }

    fun bindOutput(
        next: SceneOutput,
        width: Int,
        height: Int,
        frameHeight: Int,
        attachment: Int,
        viewportCropWidth: Int = 0,
        viewportCropHeight: Int = 0,
    ) {
        val current = boundOutput
        if (current == null || !current.output.isSameTarget(next)) {
            val started = TimeSource.Monotonic.markNow()
            unbindCurrentOutput()
            val unbound = TimeSource.Monotonic.markNow()
            if (next is SceneOutput.Texture) retiringQueue.finishBlocking(next.texture)
            val initialTextureTimestamp = if (next is SceneOutput.Texture) next.texture.timestamp else 0L
            val boundMonoNanos = System.nanoTime()
            val boundBootNanos = SystemClock.elapsedRealtimeNanos()
            val swapChain = try {
                engine.createSwapChain(next.acquireSurface())
            } catch (t: Throwable) {
                next.release()
                throw t
            }
            boundOutput = BoundOutput(
                output = next,
                swapChain = swapChain,
                attachment = attachment,
                isPresented = false,
                boundMonoNanos = boundMonoNanos,
                boundBootNanos = boundBootNanos,
                initialTextureTimestampNanos = initialTextureTimestamp,
                isFirstFrameCommitted = next !is SceneOutput.Texture || initialTextureTimestamp == 0L,
                pendingTextureUpdate = null,
                reportedViewport = null,
                reportedSettings = null,
            )
            val bound = TimeSource.Monotonic.markNow()
            timing.recordMilestone(LoadMilestone.SWAP_CHAIN_BOUND, bound)
            stage.setStale(true)
            if (stage.settings.debugLogs && bound - started >= BIND_STALL_THRESHOLD) {
                val unbindMs = unbound.minus(started).formatMillis()
                val createMs = bound.minus(unbound).formatMillis()
                logger.info(STALL_TAG, "bind scene=${timing.sceneName} unbind=${unbindMs}ms create=${createMs}ms")
            }
        } else {
            boundOutput = current.copy(attachment = attachment)
        }
        val viewport = computeCenteredViewport(
            surfaceWidth = width,
            surfaceHeight = height,
            cropWidth = viewportCropWidth,
            cropHeight = viewportCropHeight,
        )
        stage.setFrameHeight(frameHeight)
        stage.setViewport(
            left = viewport.left,
            bottom = viewport.bottom,
            width = viewport.width,
            height = viewport.height,
        )
    }

    fun unbindOutput(target: SceneOutput) {
        val current = boundOutput ?: return
        if (current.output.isSameTarget(target)) unbindCurrentOutput()
    }

    fun releaseTexture(texture: SurfaceTexture) {
        unbindOutput(SceneOutput.Texture(texture))
        retiringQueue.releaseTexture(texture)
    }

    fun markFrameShown(
        shownAt: ComparableTimeMark,
        attachment: Int,
        textureTimestampNanos: Long = NO_TIMESTAMP,
    ): Boolean {
        if (hasPendingContentChange) return true
        val current = boundOutput ?: return true
        if (!current.isPresented || attachment != latestViewAttachmentState.value || frameShown.value) return true
        if (current.output is SceneOutput.Texture && textureTimestampNanos != NO_TIMESTAMP) {
            val isFresh = isFreshTextureTimestamp(
                bound = current,
                timestampNanos = textureTimestampNanos,
                nowMonoNanos = System.nanoTime(),
                nowBootNanos = SystemClock.elapsedRealtimeNanos(),
            )
            if (!isFresh) return false
            if (!current.isFirstFrameCommitted) {
                boundOutput = current.copy(
                    pendingTextureUpdate = PendingTextureUpdate(
                        shownAt = shownAt,
                        attachment = attachment,
                        timestampNanos = textureTimestampNanos,
                    ),
                )
                return true
            }
        }
        clearFirstFrameFence()
        if (current.pendingTextureUpdate != null) boundOutput = current.copy(pendingTextureUpdate = null)
        val isPublished = synchronized(generationLock) {
            if (appliedContentGeneration != requestedContentGeneration) return@synchronized false
            frameShown.value = true
            true
        }
        if (!isPublished) return true
        timing.recordMilestone(LoadMilestone.PRESENTED, shownAt)
        loadedRenderer?.onFirstFramePresented()
        return true
    }

    actual fun beginContentChange(): Long = synchronized(generationLock) {
        val generation = ++requestedContentGeneration
        frameShown.value = false
        generation
    }

    actual fun onContentApplied(generation: Long) {
        clearFirstFrameFence()
        val current = boundOutput
        if (current != null) {
            if (current.output is SceneOutput.Texture) engine.flushAndWait()
            val initialTextureTimestamp = if (current.output is SceneOutput.Texture) {
                current.output.texture.timestamp
            } else {
                0L
            }
            boundOutput = current.copy(
                isPresented = false,
                boundMonoNanos = System.nanoTime(),
                boundBootNanos = SystemClock.elapsedRealtimeNanos(),
                initialTextureTimestampNanos = initialTextureTimestamp,
                isFirstFrameCommitted = current.output !is SceneOutput.Texture,
                pendingTextureUpdate = null,
            )
        }
        stage.setStale(true)
        synchronized(generationLock) {
            appliedContentGeneration = maxOf(appliedContentGeneration, generation)
            frameShown.value = false
        }
    }

    actual fun draw(frameTime: Duration): Boolean {
        if (hasPendingContentChange) return false
        val current = boundOutput ?: return false
        if (!stage.beginFrame(current.swapChain, frameTime)) return false
        stage.renderer.render(stage.view)
        stage.renderer.endFrame()
        val drawnAt = TimeSource.Monotonic.markNow()
        timing.recordMilestone(LoadMilestone.FIRST_DRAW, drawnAt)
        val isFirstDraw = !current.isPresented
        val presented = if (isFirstDraw) current.copy(isPresented = true) else current
        boundOutput = presented
        if (isFirstDraw && presented.output is SceneOutput.Texture && !presented.isFirstFrameCommitted) {
            trackFirstFrameCommit(presented.swapChain)
        }
        if (presented.output is SceneOutput.Holder && !frameShown.value) markFrameShown(drawnAt, presented.attachment)
        val viewport = stage.view.viewport
        val settings = stage.settings
        if (viewport !== presented.reportedViewport || settings !== presented.reportedSettings) {
            boundOutput = presented.copy(
                reportedViewport = viewport,
                reportedSettings = settings,
            )
            stage.view.getLastDynamicResolutionScale(reportedScale)
            val surfaceKind = if (presented.output is SceneOutput.Holder) "SurfaceView" else "TextureView"
            val renderedWidth = viewport.width.times(reportedScale[0]).roundToInt()
            val renderedHeight = viewport.height.times(reportedScale[1]).roundToInt()
            val message = "render ${viewport.width}x${viewport.height} $surfaceKind, " +
                "scale ${reportedScale[0]}x${reportedScale[1]} (requested ${settings.renderScale}) -> " +
                "${renderedWidth}x$renderedHeight, targetFps=${settings.targetFps ?: "display"}, " +
                "backend=${engine.backend}"
            logger.info(LOG_TAG, message)
        }
        return true
    }

    actual override fun close() {
        val previous = boundOutput
        unbindCurrentOutput()
        if (previous?.output is SceneOutput.Texture) retiringQueue.finishBlocking(previous.output.texture)
        renderer?.close()
        stage.close()
    }

    private data class PendingTextureUpdate(
        val shownAt: ComparableTimeMark,
        val attachment: Int,
        val timestampNanos: Long,
    )

    private data class BoundOutput(
        val output: SceneOutput,
        val swapChain: SwapChain,
        val attachment: Int,
        val isPresented: Boolean,
        val boundMonoNanos: Long,
        val boundBootNanos: Long,
        val initialTextureTimestampNanos: Long,
        val isFirstFrameCommitted: Boolean,
        val pendingTextureUpdate: PendingTextureUpdate?,
        val reportedViewport: Viewport?,
        val reportedSettings: RenderSettings?,
    )

    private companion object {
        const val LOG_TAG = "SceneKit"
        const val STALL_TAG = "SceneKitLaneStall"
        const val NO_TIMESTAMP = Long.MIN_VALUE
        const val CLOCK_MATCH_WINDOW_NANOS = 10_000_000_000L
        val FIRST_FRAME_FENCE_POLL = 4.milliseconds
        val BIND_STALL_THRESHOLD = 20.milliseconds
    }
}
