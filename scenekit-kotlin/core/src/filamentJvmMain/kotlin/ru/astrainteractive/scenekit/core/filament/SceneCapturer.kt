package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.SwapChain
import com.google.android.filament.SwapChainFlags
import com.google.android.filament.Texture
import com.google.android.filament.View
import com.google.android.filament.Viewport
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import ru.astrainteractive.scenekit.core.geometry.model.CaptureSize
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneCapture
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import ru.astrainteractive.scenekit.core.util.computeCaptureSize
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.Executor
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

internal class SceneCapturer(
    private val stage: SceneStage,
    lane: RenderLane,
    private val copyDispatcher: CoroutineDispatcher,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val engine = stage.engine
    private val renderer = engine.createRenderer()
    private val toLane = Executor(lane::post)
    private var surface: CaptureSurface? = null
    private var pixelSlot: PixelSlot? = null
    private var isClosed = false

    private fun resolveSwapChain(size: CaptureSize): SwapChain {
        val current = surface
        if (current != null && current.size == size) return current.swapChain
        surface = null
        current?.let { previous -> engine.destroySwapChain(previous.swapChain) }
        val created = engine.createSwapChain(
            size.width,
            size.height,
            SwapChainFlags.CONFIG_READABLE,
        )
        surface = CaptureSurface(swapChain = created, size = size)
        return created
    }

    private fun renderOnce(
        size: CaptureSize,
        buffer: ByteBuffer,
        read: CompletableDeferred<Unit>,
    ): Boolean {
        val chain = resolveSwapChain(size)
        val view = stage.view
        val liveViewport = view.viewport
        val liveResolution = view.dynamicResolutionOptions
        val descriptor = Texture.PixelBufferDescriptor(
            buffer,
            Texture.Format.RGBA,
            Texture.Type.UBYTE,
            1,
            0,
            0,
            size.width,
            toLane,
            Runnable {
                read.complete(Unit)
            },
        )
        try {
            view.viewport = Viewport(
                0,
                0,
                size.width,
                size.height,
            )
            view.dynamicResolutionOptions = View.DynamicResolutionOptions()
            renderer.clearOptions = stage.renderer.clearOptions
            if (!renderer.beginFrame(chain, 0L)) return false
            stage.renderMotionPasses(renderer)
            renderer.render(view)
            renderer.readPixels(
                0,
                0,
                size.width,
                size.height,
                descriptor,
            )
            renderer.endFrame()
        } finally {
            view.viewport = liveViewport
            view.dynamicResolutionOptions = liveResolution
        }
        engine.flush()
        return true
    }

    private suspend fun renderWhenAccepted(
        size: CaptureSize,
        buffer: ByteBuffer,
        read: CompletableDeferred<Unit>,
    ): Boolean {
        repeat(RENDER_ATTEMPTS) {
            if (isClosed) return false
            val started = TimeSource.Monotonic.markNow()
            val isRendered = renderOnce(
                size = size,
                buffer = buffer,
                read = read,
            )
            val elapsed = started.elapsedNow()
            if (stage.settings.debugLogs && elapsed >= RENDER_STALL_THRESHOLD) {
                logger.info(LOG_TAG, "capture render=${elapsed.formatMillis()}ms accepted=$isRendered")
            }
            if (isRendered) return true
            delay(RENDER_RETRY_DELAY)
        }
        return false
    }

    suspend fun capture(maxPixels: Int): SceneCapture? {
        val viewport = stage.view.viewport
        if (isClosed || viewport.width <= 0 || viewport.height <= 0) return null
        val size = computeCaptureSize(
            width = viewport.width,
            height = viewport.height,
            maxPixels = maxPixels,
        )
        val scaledFrameHeight = stage.frameHeight.toLong() * size.height / viewport.height
        val frameHeight = scaledFrameHeight.toInt().coerceAtLeast(1)
        val byteCount = size.width * size.height * BYTES_PER_PIXEL
        val existingSlot = pixelSlot
        val buffer = if (existingSlot == null || existingSlot.isInUse || existingSlot.buffer.capacity() != byteCount) {
            ByteBuffer.allocateDirect(byteCount).order(ByteOrder.nativeOrder())
        } else {
            existingSlot.buffer
        }
        pixelSlot = PixelSlot(buffer = buffer, isInUse = true)
        buffer.clear()
        val read = CompletableDeferred<Unit>()
        val isAccepted = renderWhenAccepted(
            size = size,
            buffer = buffer,
            read = read,
        )
        if (!isAccepted) {
            val current = pixelSlot
            if (current != null && current.buffer === buffer) pixelSlot = current.copy(isInUse = false)
            return null
        }
        val deadline = TimeSource.Monotonic.markNow() + READ_TIMEOUT
        while (!read.isCompleted) {
            if (isClosed) return null
            if (deadline.hasPassedNow()) {
                if (stage.settings.debugLogs) {
                    logger.warn(LOG_TAG, "capture readback timed out size=${size.width}x${size.height}")
                }
                return null
            }
            renderer.skipFrame(0L)
            withTimeoutOrNull(KICK_INTERVAL) { read.await() }
        }
        val rgba = try {
            withContext(copyDispatcher) {
                val bytes = ByteArray(buffer.capacity())
                buffer.duplicate().apply { position(0) }.get(bytes)
                bytes
            }
        } finally {
            val current = pixelSlot
            if (current != null && current.buffer === buffer) pixelSlot = current.copy(isInUse = false)
        }
        return SceneCapture(
            width = size.width,
            height = size.height,
            frameHeight = frameHeight,
            rgba = rgba,
        )
    }

    override fun close() {
        isClosed = true
        surface?.let { current -> engine.destroySwapChain(current.swapChain) }
        surface = null
        engine.destroyRenderer(renderer)
    }

    fun interface Factory {
        operator fun invoke(stage: SceneStage): SceneCapturer
    }

    private data class CaptureSurface(
        val swapChain: SwapChain,
        val size: CaptureSize,
    )

    private data class PixelSlot(
        val buffer: ByteBuffer,
        val isInUse: Boolean,
    )

    private companion object {
        const val LOG_TAG = "SceneKitLaneStall"
        const val BYTES_PER_PIXEL = 4
        const val RENDER_ATTEMPTS = 3
        val RENDER_STALL_THRESHOLD = 20.milliseconds
        val RENDER_RETRY_DELAY = 16.milliseconds
        val KICK_INTERVAL = 8.milliseconds
        val READ_TIMEOUT = 2.seconds
    }
}
