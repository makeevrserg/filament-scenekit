package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.SceneCapture
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.flipperdevices.scenekit.core.stats.formatNanosAsMillis
import com.google.android.filament.SwapChain
import com.google.android.filament.SwapChainFlags
import com.google.android.filament.Texture
import com.google.android.filament.View
import com.google.android.filament.Viewport
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.Executor
import kotlin.math.sqrt
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeoutOrNull

internal class SceneCapturer(private val stage: SceneStage, lane: RenderLane) : AutoCloseable {
    private val engine = stage.engine
    private val renderer = engine.createRenderer()
    private val toLane = Executor(lane::post)
    private var swapChain: SwapChain? = null
    private var chainWidth = 0
    private var chainHeight = 0
    private var pixels: ByteBuffer = ByteBuffer.allocateDirect(0)
    private var isPixelsInUse = false
    private var isClosed = false

    suspend fun capture(maxPixels: Int): SceneCapture? {
        val viewport = stage.view.viewport
        if (isClosed || viewport.width <= 0 || viewport.height <= 0) return null
        val size = fitPixels(viewport.width, viewport.height, maxPixels)
        val frameHeight = (stage.frameHeight.toLong() * size.height / viewport.height).toInt().coerceAtLeast(1)
        val buffer = takePixels(size.width * size.height * BYTES_PER_PIXEL)
        val read = CompletableDeferred<Unit>()
        if (!renderWhenAccepted(size, buffer, read)) {
            if (pixels === buffer) isPixelsInUse = false
            return null
        }
        if (!awaitRead(read)) return null
        val rgba = ByteArray(buffer.capacity())
        buffer.position(0)
        buffer.get(rgba)
        return SceneCapture(size.width, size.height, frameHeight, rgba)
    }

    override fun close() {
        isClosed = true
        swapChain?.let(engine::destroySwapChain)
        swapChain = null
        engine.destroyRenderer(renderer)
    }

    private fun takePixels(byteCount: Int): ByteBuffer {
        if (isPixelsInUse || pixels.capacity() != byteCount) {
            pixels = ByteBuffer.allocateDirect(byteCount).order(ByteOrder.nativeOrder())
        }
        isPixelsInUse = true
        pixels.clear()
        return pixels
    }

    private suspend fun renderWhenAccepted(size: CaptureSize, buffer: ByteBuffer, read: CompletableDeferred<Unit>): Boolean {
        repeat(RENDER_ATTEMPTS) {
            if (isClosed) return false
            val started = System.nanoTime()
            val isRendered = renderOnce(size, buffer, read)
            val elapsed = System.nanoTime() - started
            if (stage.settings.debugLogs && elapsed >= RENDER_STALL_NANOS) println("SceneKitLaneStall capture render=${formatNanosAsMillis(elapsed)}ms accepted=$isRendered")
            if (isRendered) return true
            delay(RENDER_RETRY_DELAY)
        }
        return false
    }

    private fun renderOnce(size: CaptureSize, buffer: ByteBuffer, read: CompletableDeferred<Unit>): Boolean {
        val chain = resizeChain(size)
        val view = stage.view
        val liveViewport = view.viewport
        val liveResolution = view.dynamicResolutionOptions
        val descriptor = Texture.PixelBufferDescriptor(
            buffer, Texture.Format.RGBA, Texture.Type.UBYTE, 1, 0, 0, size.width, toLane,
            Runnable {
                if (pixels === buffer) isPixelsInUse = false
                read.complete(Unit)
            },
        )
        try {
            view.viewport = Viewport(0, 0, size.width, size.height)
            view.dynamicResolutionOptions = View.DynamicResolutionOptions()
            renderer.clearOptions = stage.renderer.clearOptions
            if (!renderer.beginFrame(chain, 0L)) return false
            renderer.render(view)
            renderer.readPixels(0, 0, size.width, size.height, descriptor)
            renderer.endFrame()
        } finally {
            view.viewport = liveViewport
            view.dynamicResolutionOptions = liveResolution
        }
        engine.flush()
        return true
    }

    private suspend fun awaitRead(read: CompletableDeferred<Unit>): Boolean {
        val deadline = TimeSource.Monotonic.markNow() + READ_TIMEOUT
        while (!read.isCompleted) {
            if (isClosed || deadline.hasPassedNow()) return false
            engine.flush()
            withTimeoutOrNull(KICK_INTERVAL) { read.await() }
        }
        return true
    }

    private fun resizeChain(size: CaptureSize): SwapChain {
        val current = swapChain
        if (current != null && chainWidth == size.width && chainHeight == size.height) return current
        current?.let(engine::destroySwapChain)
        chainWidth = size.width
        chainHeight = size.height
        return engine.createSwapChain(size.width, size.height, SwapChainFlags.CONFIG_READABLE).also { created -> swapChain = created }
    }

    private class CaptureSize(val width: Int, val height: Int)

    private companion object {
        const val BYTES_PER_PIXEL = 4
        const val RENDER_ATTEMPTS = 3
        const val RENDER_STALL_NANOS = 20_000_000L
        val RENDER_RETRY_DELAY = 16.milliseconds
        val KICK_INTERVAL = 8.milliseconds
        val READ_TIMEOUT = 2.seconds

        fun fitPixels(width: Int, height: Int, maxPixels: Int): CaptureSize {
            val pixels = width.toLong() * height
            if (pixels <= maxPixels) return CaptureSize(width, height)
            val scale = sqrt(maxPixels.toDouble() / pixels)
            return CaptureSize((width * scale).toInt().coerceAtLeast(1), (height * scale).toInt().coerceAtLeast(1))
        }
    }
}
