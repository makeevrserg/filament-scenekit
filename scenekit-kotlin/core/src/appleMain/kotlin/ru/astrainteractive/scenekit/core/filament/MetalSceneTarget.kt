package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFSwapChain
import kotlinx.cinterop.CPointer
import platform.CoreGraphics.CGSizeMake
import platform.Foundation.NSRunLoop
import platform.Foundation.NSRunLoopCommonModes
import platform.QuartzCore.CADisplayLink
import platform.QuartzCore.CAMetalLayer
import ru.astrainteractive.scenekit.filamentapple.skf_engine_flush_and_wait
import ru.astrainteractive.scenekit.filamentapple.skf_swapchain_create
import ru.astrainteractive.scenekit.filamentapple.skf_swapchain_destroy

public class MetalSceneTarget(private val layer: CAMetalLayer) {
    private var swapChain: CPointer<SKFSwapChain>? = null
    private var link: CADisplayLink? = null
    private var scene: SceneKitScene? = null
    private var width: Int = 0
    private var height: Int = 0
    private var isVisible: Boolean = true

    public fun attach(newLink: CADisplayLink?) {
        RenderLane.post {
            link?.invalidate()
            link = newLink
            scene?.core?.resumeDisplay()
            updatePlayback()
            newLink?.addToRunLoop(NSRunLoop.currentRunLoop, NSRunLoopCommonModes)
        }
    }

    public fun resize(drawableWidth: Int, drawableHeight: Int) {
        RenderLane.post {
            width = drawableWidth
            height = drawableHeight
            layer.drawableSize = CGSizeMake(drawableWidth.toDouble(), drawableHeight.toDouble())
            scene?.core?.stage?.isStale = true
            updatePlayback()
        }
    }

    public fun updateVisibility(visible: Boolean) {
        RenderLane.post {
            isVisible = visible
            updatePlayback()
        }
    }

    public fun show(newScene: SceneKitScene?) {
        RenderLane.post {
            scene = newScene
            newScene?.core?.resumeDisplay()
            updatePlayback()
        }
    }

    public fun step(timestamp: Double) {
        val core = scene?.core ?: return
        val chain = swapChain ?: return
        if (width <= 0 || height <= 0) return
        core.advance(timestamp)
        core.draw(chain, width, height)
    }

    public fun close() {
        RenderLane.post {
            link?.invalidate()
            link = null
            scene = null
            val chain = swapChain ?: return@post
            skf_engine_flush_and_wait(SceneKitRuntime.engine)
            skf_swapchain_destroy(SceneKitRuntime.engine, chain)
            swapChain = null
        }
    }

    private fun updatePlayback() {
        val currentLink = link ?: return
        currentLink.paused = !isVisible || scene == null || width <= 0 || height <= 0
    }

    init {
        RenderLane.post { swapChain = skf_swapchain_create(SceneKitRuntime.engine, layer) }
    }
}
