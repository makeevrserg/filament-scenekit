package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.SwapChain
import com.google.android.filament.SwapChainFlags
import com.google.android.filament.Texture
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import ru.astrainteractive.scenekit.core.model.SceneFrame
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.Executor
import javax.swing.SwingUtilities
import kotlin.time.Duration

internal class OffscreenTarget(
    val stage: SceneStage,
    private val lane: RenderLane,
) : AutoCloseable {
    private val engine: Engine = stage.engine
    private val slots = arrayOfNulls<ByteBuffer>(2)
    private val busy = BooleanArray(2)
    private val toMain = Executor(SwingUtilities::invokeLater)
    private val latest = MutableStateFlow<SceneFrame?>(null)
    private val frameShown = MutableStateFlow(false)
    private val generationLock = Any()
    private var requestedContentGeneration = 0L
    private var appliedContentGeneration = 0L
    private var surface: OffscreenSurface? = null
    private var surfaceGeneration = 0
    private var drawn = 0L
    private var front = ByteArray(0)

    val frames: StateFlow<SceneFrame?> = latest.asStateFlow()
    val isFrameShown: StateFlow<Boolean> = frameShown.asStateFlow()
    val hasPendingContentChange: Boolean
        get() = synchronized(generationLock) { appliedContentGeneration != requestedContentGeneration }

    private fun publishFrame(
        index: Long,
        frameWidth: Int,
        frameHeight: Int,
        buffer: ByteBuffer,
    ) {
        val size = frameWidth * frameHeight * BYTES_PER_PIXEL
        if (front.size != size) front = ByteArray(size)
        buffer.position(0)
        buffer.get(
            front,
            0,
            size,
        )
        latest.value = SceneFrame(
            index = index,
            width = frameWidth,
            height = frameHeight,
            rgba = front,
        )
    }

    fun resize(newWidth: Int, newHeight: Int) {
        val current = surface
        val isUnchanged = current != null && current.width == newWidth && current.height == newHeight
        if (newWidth <= 0 || newHeight <= 0 || isUnchanged) return
        val nextGeneration = ++surfaceGeneration
        surface = null
        current?.let { previous -> engine.destroySwapChain(previous.swapChain) }
        surface = OffscreenSurface(
            swapChain = engine.createSwapChain(
                newWidth,
                newHeight,
                SwapChainFlags.CONFIG_READABLE,
            ),
            width = newWidth,
            height = newHeight,
            generation = nextGeneration,
        )
        stage.setViewport(newWidth, newHeight)
        slots.fill(null)
        frameShown.value = false
    }

    fun beginContentChange(): Long = synchronized(generationLock) {
        val generation = ++requestedContentGeneration
        frameShown.value = false
        generation
    }

    fun onContentApplied(generation: Long) {
        stage.setStale(true)
        synchronized(generationLock) {
            appliedContentGeneration = maxOf(appliedContentGeneration, generation)
            frameShown.value = false
        }
    }

    fun renderFrame(isForced: Boolean = false): Long? {
        val renderedGeneration = synchronized(generationLock) {
            if (appliedContentGeneration != requestedContentGeneration) return null
            appliedContentGeneration
        }
        val active = surface ?: return null
        val slot = busy.indexOfFirst { isBusy -> !isBusy }
        if (slot < 0) {
            stage.frameStats.recordDropped()
            return null
        }
        val renderer = stage.renderer
        if (!stage.beginFrame(active.swapChain, Duration.ZERO) && !isForced) return null
        renderer.render(stage.view)
        val expectedBytes = active.width * active.height * BYTES_PER_PIXEL
        val buffer = slots[slot]?.takeIf { existing -> existing.capacity() == expectedBytes }
            ?: ByteBuffer.allocateDirect(expectedBytes)
                .order(ByteOrder.nativeOrder())
                .also { allocated -> slots[slot] = allocated }
        buffer.clear()
        busy[slot] = true
        val index = ++drawn
        val descriptor = Texture.PixelBufferDescriptor(
            buffer,
            Texture.Format.RGBA,
            Texture.Type.UBYTE,
            1,
            0,
            0,
            active.width,
            toMain,
            Runnable {
                val isRequested = synchronized(generationLock) { renderedGeneration == requestedContentGeneration }
                if (isRequested) {
                    publishFrame(
                        index = index,
                        frameWidth = active.width,
                        frameHeight = active.height,
                        buffer = buffer,
                    )
                }
                lane.laneScope.launch {
                    busy[slot] = false
                    if (active.generation != surface?.generation) return@launch
                    synchronized(generationLock) {
                        val isCurrentContent = renderedGeneration == appliedContentGeneration &&
                            appliedContentGeneration == requestedContentGeneration
                        if (isCurrentContent) frameShown.value = true
                    }
                }
            },
        )
        renderer.readPixels(
            0,
            0,
            active.width,
            active.height,
            descriptor,
        )
        renderer.endFrame()
        return index
    }

    override fun close() {
        engine.flushAndWait()
        surface?.let { current -> engine.destroySwapChain(current.swapChain) }
        surface = null
        stage.close()
    }

    private data class OffscreenSurface(
        val swapChain: SwapChain,
        val width: Int,
        val height: Int,
        val generation: Int,
    )

    private companion object {
        const val BYTES_PER_PIXEL = 4
    }
}
