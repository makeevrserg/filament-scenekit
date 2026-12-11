package com.flipperdevices.scenekit.core.filament

import android.graphics.SurfaceTexture
import android.util.Log
import android.view.Surface
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.image.BitmapImageDecoder
import com.flipperdevices.scenekit.core.model.RenderSettings
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.flipperdevices.scenekit.core.stats.LoadTiming
import com.flipperdevices.scenekit.core.stats.formatNanosAsMillis
import com.google.android.filament.Engine
import com.google.android.filament.Fence
import com.google.android.filament.SwapChain
import com.google.android.filament.Viewport
import kotlin.math.roundToInt
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

internal actual class SceneTarget actual constructor(
    sceneEngine: SceneEngine,
    private val lane: RenderLane,
) : AutoCloseable {
    actual val timing = LoadTiming(System.nanoTime())
    private val engine = sceneEngine.engine
    actual val stage = SceneStage(sceneEngine, scalesInView = true)
    private var loadedRenderer: SceneRenderer? = null
    actual val renderer: SceneRenderer? get() = loadedRenderer
    private var output: SceneOutput? = null
    private var swapChain: SwapChain? = null
    private var isPresentedSinceBind = false
    private val frameShown = MutableStateFlow(false)
    actual val isFrameShown: StateFlow<Boolean> = frameShown.asStateFlow()
    private var reportedViewport: Viewport? = null
    private var reportedSettings: RenderSettings? = null
    private val reportedScale = FloatArray(2)
    @Volatile
    var latestViewAttachment = 0
        private set
    private var outputAttachment = 0
    private val retiring = ArrayList<RetiringOutput>()
    private var isPollingRetired = false

    actual suspend fun load(folder: SceneFolder, loadJob: Job): SceneRenderer {
        val loaded = SceneRenderer(stage, folder, BitmapImageDecoder, loadJob, lane.laneScope, timing)
        loaded.build()
        loadedRenderer = loaded
        timing.markBuilt(System.nanoTime())
        return loaded
    }

    fun attachView(attachment: Int) {
        latestViewAttachment = attachment
        frameShown.value = false
    }

    fun bindSurface(texture: SurfaceTexture, width: Int, height: Int, frameHeight: Int, attachment: Int) {
        val bound = output as? SceneOutput.Texture
        if (bound?.texture !== texture) bindOutput(SceneOutput.Texture(texture))
        outputAttachment = attachment
        resize(width, height, frameHeight)
    }

    fun bindSurface(surface: Surface, width: Int, height: Int, frameHeight: Int, attachment: Int) {
        val bound = output as? SceneOutput.Holder
        if (bound?.surface !== surface) bindOutput(SceneOutput.Holder(surface))
        outputAttachment = attachment
        resize(width, height, frameHeight)
    }

    fun unbindSurface(texture: SurfaceTexture) {
        val bound = output as? SceneOutput.Texture
        if (bound?.texture === texture) unbindOutput()
    }

    fun unbindSurface(surface: Surface) {
        val bound = output as? SceneOutput.Holder
        if (bound?.surface === surface) unbindOutput()
    }

    fun releaseSurface(texture: SurfaceTexture) {
        unbindSurface(texture)
        val pending = retiring.firstOrNull { item -> item.output.texture === texture }
        if (pending == null) texture.release() else pending.texture = texture
    }

    actual fun draw(frameTimeNanos: Long): Boolean {
        val bound = output ?: return false
        val chain = swapChain ?: return false
        if (!stage.beginFrame(chain, frameTimeNanos)) return false
        stage.renderer.render(stage.view)
        stage.renderer.endFrame()
        val drawnNanos = System.nanoTime()
        timing.markFirstDraw(drawnNanos)
        isPresentedSinceBind = true
        if (bound is SceneOutput.Holder && !frameShown.value) markFrameShown(drawnNanos, outputAttachment)
        reportRenderSize(bound)
        return true
    }

    fun markFrameShown(shownNanos: Long, attachment: Int) {
        if (!isPresentedSinceBind || attachment != latestViewAttachment) return
        frameShown.value = true
        timing.markPresented(shownNanos)
    }

    actual override fun close() {
        unbindOutput()
        finishRetiredBlocking()
        renderer?.close()
        stage.close()
    }

    private fun bindOutput(next: SceneOutput) {
        val started = System.nanoTime()
        unbindOutput()
        val unbound = System.nanoTime()
        if (next is SceneOutput.Texture) finishRetiredBlocking(next.texture)
        output = next
        swapChain = engine.createSwapChain(next.surface)
        val bound = System.nanoTime()
        timing.markSwapChainBound(bound)
        stage.markStale()
        if (stage.settings.debugLogs && bound - started >= BIND_STALL_NANOS) {
            println("SceneKitLaneStall bind scene=${timing.sceneName} unbind=${formatNanosAsMillis(unbound - started)}ms create=${formatNanosAsMillis(bound - unbound)}ms")
        }
    }

    private fun resize(width: Int, height: Int, frameHeight: Int) {
        stage.setFrameHeight(frameHeight)
        stage.setViewport(width, height)
    }

    private fun unbindOutput() {
        val chain = swapChain
        val previous = output
        swapChain = null
        output = null
        reportedViewport = null
        reportedSettings = null
        forgetShownFrame()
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
            is SceneOutput.Texture -> retire(window, previous)
        }
    }

    private fun retire(window: Long, previous: SceneOutput.Texture) {
        val fence = engine.createFence()
        engine.flush()
        retiring += RetiringOutput(window, previous, fence)
        if (isPollingRetired) return
        isPollingRetired = true
        lane.laneScope.launch {
            while (retiring.isNotEmpty()) {
                delay(RETIRE_POLL_INTERVAL)
                finishSignalledRetired()
            }
            isPollingRetired = false
        }
    }

    private fun finishSignalledRetired() {
        val iterator = retiring.iterator()
        while (iterator.hasNext()) {
            val item = iterator.next()
            if (item.fence.wait(Fence.Mode.FLUSH, 0L) == Fence.FenceStatus.TIMEOUT_EXPIRED) continue
            iterator.remove()
            item.finish(engine)
        }
    }

    private fun finishRetiredBlocking(texture: SurfaceTexture? = null) {
        val iterator = retiring.iterator()
        while (iterator.hasNext()) {
            val item = iterator.next()
            if (texture != null && item.output.texture !== texture) continue
            iterator.remove()
            item.fence.wait(Fence.Mode.FLUSH)
            item.finish(engine)
        }
    }

    private class RetiringOutput(val window: Long, val output: SceneOutput.Texture, val fence: Fence) {
        var texture: SurfaceTexture? = null

        fun finish(engine: Engine) {
            Engine.releaseNativeWindow(window)
            output.release()
            texture?.release()
            engine.destroyFence(fence)
        }
    }

    private fun forgetShownFrame() {
        isPresentedSinceBind = false
        frameShown.value = false
    }

    private fun reportRenderSize(bound: SceneOutput) {
        val viewport = stage.view.viewport
        val settings = stage.settings
        if (viewport === reportedViewport && settings === reportedSettings) return
        reportedViewport = viewport
        reportedSettings = settings
        stage.view.getLastDynamicResolutionScale(reportedScale)
        val surfaceKind = if (bound is SceneOutput.Holder) "SurfaceView" else "TextureView"
        val renderedWidth = (viewport.width * reportedScale[0]).roundToInt()
        val renderedHeight = (viewport.height * reportedScale[1]).roundToInt()
        Log.i(
            LOG_TAG,
            "render ${viewport.width}x${viewport.height} $surfaceKind, scale ${reportedScale[0]}x${reportedScale[1]} " +
                "(requested ${settings.renderScale}) -> ${renderedWidth}x$renderedHeight, " +
                "targetFps=${settings.targetFps ?: "display"}, backend=${engine.backend}",
        )
    }

    private companion object {
        const val LOG_TAG = "SceneKit"
        val RETIRE_POLL_INTERVAL = 4.milliseconds
        const val BIND_STALL_NANOS = 20_000_000L
    }
}
