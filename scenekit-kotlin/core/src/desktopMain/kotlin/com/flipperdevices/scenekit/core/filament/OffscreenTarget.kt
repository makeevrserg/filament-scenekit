package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.SceneFrame
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.google.android.filament.Engine
import com.google.android.filament.SwapChain
import com.google.android.filament.SwapChainFlags
import com.google.android.filament.Texture
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.Executor
import javax.swing.SwingUtilities
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch


internal class OffscreenTarget(sceneEngine: SceneEngine, private val lane: RenderLane) : AutoCloseable {
    val engine: Engine = sceneEngine.engine
    val stage = SceneStage(sceneEngine, scalesInView = false)
    private var swapChain: SwapChain? = null
    private var width = 0
    private var height = 0
    private val slots = arrayOfNulls<ByteBuffer>(2)
    private val busy = BooleanArray(2)
    private val toMain = Executor { job -> SwingUtilities.invokeLater(job) }
    private var drawn = 0L
    private var front = ByteArray(0)
    private val latest = MutableStateFlow<SceneFrame?>(null)
    val frames: StateFlow<SceneFrame?> = latest.asStateFlow()
    private val frameShown = MutableStateFlow(false)
    val isFrameShown: StateFlow<Boolean> = frameShown.asStateFlow()
    private var sizeGeneration = 0

    fun resize(w: Int, h: Int) {
        if (w <= 0 || h <= 0 || (w == width && h == height)) return
        swapChain?.let { engine.destroySwapChain(it) }
        swapChain = engine.createSwapChain(w, h, SwapChainFlags.CONFIG_READABLE)
        width = w
        height = h
        stage.setViewport(w, h)
        slots.fill(null)
        sizeGeneration++
        frameShown.value = false
    }

    fun frame(force: Boolean = false): Long? {
        val chain = swapChain ?: return null
        val slot = busy.indexOfFirst { !it }
        if (slot < 0) {
            stage.frameStats.dropped()
            return null
        }
        val renderer = stage.renderer
        if (!stage.beginFrame(chain, 0L) && !force) return null
        renderer.render(stage.view)
        val w = width
        val h = height
        val buffer = slots[slot]?.takeIf { it.capacity() == w * h * 4 }
            ?: ByteBuffer.allocateDirect(w * h * 4).order(ByteOrder.nativeOrder()).also { slots[slot] = it }
        buffer.clear()
        busy[slot] = true
        val index = ++drawn
        val generation = sizeGeneration
        renderer.readPixels(
            0, 0, w, h,
            Texture.PixelBufferDescriptor(buffer, Texture.Format.RGBA, Texture.Type.UBYTE, 1, 0, 0, w, toMain, Runnable {
                publish(index, w, h, buffer)
                lane.laneScope.launch {
                    busy[slot] = false
                    if (generation == sizeGeneration) frameShown.value = true
                }
            }),
        )
        renderer.endFrame()
        return index
    }

    private fun publish(index: Long, w: Int, h: Int, buffer: ByteBuffer) {
        val size = w * h * BYTES_PER_PIXEL
        if (front.size != size) front = ByteArray(size)
        buffer.position(0)
        buffer.get(front, 0, size)
        latest.value = SceneFrame(index, w, h, front)
    }

    override fun close() {
        engine.flushAndWait()
        swapChain?.let { engine.destroySwapChain(it) }
        stage.close()
    }

    private companion object {
        const val BYTES_PER_PIXEL = 4
    }
}
