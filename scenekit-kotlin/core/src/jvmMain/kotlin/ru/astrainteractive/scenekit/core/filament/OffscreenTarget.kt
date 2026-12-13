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
    private var swapChain: SwapChain? = null
    private var width = 0
    private var height = 0
    private val slots = arrayOfNulls<ByteBuffer>(2)
    private val busy = BooleanArray(2)
    private val toMain = Executor(SwingUtilities::invokeLater)
    private var drawn = 0L
    private var front = ByteArray(0)
    private val latest = MutableStateFlow<SceneFrame?>(null)
    private val frameShown = MutableStateFlow(false)
    private var sizeGeneration = 0

    val frames: StateFlow<SceneFrame?> = latest.asStateFlow()
    val isFrameShown: StateFlow<Boolean> = frameShown.asStateFlow()

    fun resize(newWidth: Int, newHeight: Int) {
        if (newWidth <= 0 || newHeight <= 0 || (newWidth == width && newHeight == height)) return
        swapChain?.let(engine::destroySwapChain)
        swapChain = engine.createSwapChain(
            newWidth,
            newHeight,
            SwapChainFlags.CONFIG_READABLE,
        )
        width = newWidth
        height = newHeight
        stage.setViewport(newWidth, newHeight)
        slots.fill(null)
        sizeGeneration++
        frameShown.value = false
    }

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

    fun renderFrame(isForced: Boolean = false): Long? {
        val chain = swapChain ?: return null
        val slot = busy.indexOfFirst { isBusy -> !isBusy }
        if (slot < 0) {
            stage.frameStats.recordDropped()
            return null
        }
        val renderer = stage.renderer
        if (!stage.beginFrame(chain, Duration.ZERO) && !isForced) return null
        renderer.render(stage.view)
        val frameWidth = width
        val frameHeight = height
        val expectedBytes = frameWidth * frameHeight * BYTES_PER_PIXEL
        val buffer = slots[slot]?.takeIf { existing -> existing.capacity() == expectedBytes }
            ?: ByteBuffer.allocateDirect(expectedBytes)
                .order(ByteOrder.nativeOrder())
                .also { allocated -> slots[slot] = allocated }
        buffer.clear()
        busy[slot] = true
        val index = ++drawn
        val generation = sizeGeneration
        val descriptor = Texture.PixelBufferDescriptor(
            buffer,
            Texture.Format.RGBA,
            Texture.Type.UBYTE,
            1,
            0,
            0,
            frameWidth,
            toMain,
            Runnable {
                publishFrame(
                    index = index,
                    frameWidth = frameWidth,
                    frameHeight = frameHeight,
                    buffer = buffer,
                )
                lane.laneScope.launch {
                    busy[slot] = false
                    if (generation == sizeGeneration) frameShown.value = true
                }
            },
        )
        renderer.readPixels(
            0,
            0,
            frameWidth,
            frameHeight,
            descriptor,
        )
        renderer.endFrame()
        return index
    }

    override fun close() {
        engine.flushAndWait()
        swapChain?.let(engine::destroySwapChain)
        stage.close()
    }

    private companion object {
        const val BYTES_PER_PIXEL = 4
    }
}
