package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.SwapChain
import com.google.android.filament.SwapChainFlags
import com.google.android.filament.Texture
import ru.astrainteractive.scenekit.core.geometry.model.CaptureSize
import ru.astrainteractive.scenekit.core.model.SceneCaptureError
import java.nio.ByteBuffer
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicBoolean

internal class SceneFrameReader(private val stage: SceneStage) : AutoCloseable {
    private val engine: Engine = stage.engine
    private val renderer = stage.renderer
    private val runInline = Executor(Runnable::run)
    private val largestSide: Int = Texture.getMaxTextureSize(engine, Texture.Sampler.SAMPLER_2D)
    private var surface: ReadSurface? = null

    private fun destroySurface() {
        surface?.let { current -> engine.destroySwapChain(current.swapChain) }
        surface = null
    }

    private fun resolveSwapChain(size: CaptureSize): SwapChain {
        surface?.takeIf { current -> current.size == size }?.let { current -> return current.swapChain }
        destroySurface()
        val created = engine.createSwapChain(
            size.width,
            size.height,
            SwapChainFlags.CONFIG_READABLE,
        )
        surface = ReadSurface(swapChain = created, size = size)
        return created
    }

    private fun beginFrame(swapChain: SwapChain) {
        repeat(BEGIN_ATTEMPTS) {
            if (renderer.beginFrame(swapChain, 0L)) return
            engine.flushAndWait()
        }
        throw SceneCaptureError("Filament did not draw the frame", null)
    }

    private fun drawFrame(swapChain: SwapChain, readAction: () -> Unit) {
        beginFrame(swapChain)
        stage.renderMotionPasses(renderer)
        renderer.render(stage.view)
        readAction.invoke()
        renderer.endFrame()
    }

    fun readFrame(size: CaptureSize, pixels: ByteBuffer) {
        if (size.width !in 1..largestSide || size.height !in 1..largestSide) {
            val message = "a ${size.width}x${size.height} frame is not possible: each side is 1 to $largestSide pixels"
            throw SceneCaptureError(message, null)
        }
        val byteCount = size.width.toLong() * size.height * BYTES_PER_PIXEL
        require(pixels.isDirect && pixels.capacity().toLong() == byteCount) {
            "the frame needs a direct buffer of $byteCount bytes, not ${pixels.capacity()}"
        }
        val swapChain = resolveSwapChain(size)
        stage.setViewport(size.width, size.height)
        drawFrame(swapChain) {}
        val isRead = AtomicBoolean(false)
        val descriptor = Texture.PixelBufferDescriptor(
            pixels,
            Texture.Format.RGBA,
            Texture.Type.UBYTE,
            1,
            0,
            0,
            size.width,
            runInline,
        ) {
            isRead.set(true)
        }
        drawFrame(swapChain) {
            renderer.readPixels(
                0,
                0,
                size.width,
                size.height,
                descriptor,
            )
        }
        while (!isRead.get()) engine.flushAndWait()
    }

    override fun close() {
        engine.flushAndWait()
        destroySurface()
    }

    private data class ReadSurface(
        val swapChain: SwapChain,
        val size: CaptureSize,
    )

    private companion object {
        const val BEGIN_ATTEMPTS = 10
        const val BYTES_PER_PIXEL = 4
    }
}
