package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import com.google.android.filament.Engine
import com.google.android.filament.SwapChain
import com.google.android.filament.Viewport
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.core.pacing.memory.FrameStatsCollector
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import kotlin.math.roundToInt
import kotlin.time.ComparableTimeMark
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.TimeSource

internal actual class SceneTarget actual constructor(
    sceneEngine: SceneEngine,
    lane: RenderLane,
    actual val timing: LoadTiming,
    frameStats: FrameStatsCollector,
    settingsApplierFactory: RenderSettingsApplier.Factory,
    private val rendererFactory: SceneRenderer.Factory,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val engine = sceneEngine.engine
    private val retiringQueue = RetiringOutputQueue(engine, lane)
    private var loadedRenderer: SceneRenderer? = null
    private var output: SceneOutput? = null
    private var swapChain: SwapChain? = null
    private var isPresentedSinceBind = false
    private val frameShown = MutableStateFlow(false)
    private val latestViewAttachmentState = MutableStateFlow(0)
    private var outputAttachment = 0
    private var reportedViewport: Viewport? = null
    private var reportedSettings: RenderSettings? = null
    private val reportedScale = FloatArray(2)

    actual val stage: SceneStage = SceneStage(
        sceneEngine = sceneEngine,
        frameStats = frameStats,
        settingsApplierFactory = settingsApplierFactory,
        scalesInView = true,
    )
    actual val renderer: SceneRenderer?
        get() = loadedRenderer
    actual val isFrameShown: StateFlow<Boolean> = frameShown.asStateFlow()
    val latestViewAttachment: Int
        get() = latestViewAttachmentState.value

    private fun unbindCurrentOutput() {
        val chain = swapChain
        val previous = output
        swapChain = null
        output = null
        reportedViewport = null
        reportedSettings = null
        isPresentedSinceBind = false
        frameShown.value = false
        if (chain == null) {
            previous?.release()
            return
        }
        val window = engine.destroySwapChainKeepingWindow(chain)
        when (previous) {
            null -> Engine.releaseNativeWindow(window)
            is SceneOutput.Holder -> {
                engine.flushAndWait()
                Engine.releaseNativeWindow(window)
                previous.release()
            }
            is SceneOutput.Texture -> retiringQueue.retire(window, previous)
        }
    }

    actual suspend fun load(folder: SceneFolder, loadJob: Job): SceneRenderer {
        val loaded = rendererFactory.invoke(
            stage = stage,
            folder = folder,
            loadJob = loadJob,
            timing = timing,
        )
        loaded.build()
        loadedRenderer = loaded
        timing.recordMilestone(LoadMilestone.BUILT, TimeSource.Monotonic.markNow())
        return loaded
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
    ) {
        val current = output
        if (current == null || !current.isSameTarget(next)) {
            val started = TimeSource.Monotonic.markNow()
            unbindCurrentOutput()
            val unbound = TimeSource.Monotonic.markNow()
            if (next is SceneOutput.Texture) retiringQueue.finishBlocking(next.texture)
            output = next
            swapChain = engine.createSwapChain(next.acquireSurface())
            val bound = TimeSource.Monotonic.markNow()
            timing.recordMilestone(LoadMilestone.SWAP_CHAIN_BOUND, bound)
            stage.setStale(true)
            if (stage.settings.debugLogs && bound - started >= BIND_STALL_THRESHOLD) {
                val unbindMs = unbound.minus(started).formatMillis()
                val createMs = bound.minus(unbound).formatMillis()
                logger.info(STALL_TAG, "bind scene=${timing.sceneName} unbind=${unbindMs}ms create=${createMs}ms")
            }
        }
        outputAttachment = attachment
        stage.setFrameHeight(frameHeight)
        stage.setViewport(width, height)
    }

    fun unbindOutput(target: SceneOutput) {
        val current = output ?: return
        if (current.isSameTarget(target)) unbindCurrentOutput()
    }

    fun releaseTexture(texture: SurfaceTexture) {
        unbindOutput(SceneOutput.Texture(texture))
        retiringQueue.releaseTexture(texture)
    }

    fun markFrameShown(shownAt: ComparableTimeMark, attachment: Int) {
        if (!isPresentedSinceBind || attachment != latestViewAttachmentState.value) return
        frameShown.value = true
        timing.recordMilestone(LoadMilestone.PRESENTED, shownAt)
    }

    actual fun draw(frameTime: Duration): Boolean {
        val bound = output ?: return false
        val chain = swapChain ?: return false
        if (!stage.beginFrame(chain, frameTime)) return false
        stage.renderer.render(stage.view)
        stage.renderer.endFrame()
        val drawnAt = TimeSource.Monotonic.markNow()
        timing.recordMilestone(LoadMilestone.FIRST_DRAW, drawnAt)
        isPresentedSinceBind = true
        if (bound is SceneOutput.Holder && !frameShown.value) markFrameShown(drawnAt, outputAttachment)
        val viewport = stage.view.viewport
        val settings = stage.settings
        if (viewport !== reportedViewport || settings !== reportedSettings) {
            reportedViewport = viewport
            reportedSettings = settings
            stage.view.getLastDynamicResolutionScale(reportedScale)
            val surfaceKind = if (bound is SceneOutput.Holder) "SurfaceView" else "TextureView"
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
        unbindCurrentOutput()
        retiringQueue.finishBlocking()
        renderer?.close()
        stage.close()
    }

    private companion object {
        const val LOG_TAG = "SceneKit"
        const val STALL_TAG = "SceneKitLaneStall"
        val BIND_STALL_THRESHOLD = 20.milliseconds
    }
}
