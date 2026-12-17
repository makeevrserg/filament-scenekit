package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFSwapChain
import kotlinx.cinterop.CPointer
import platform.CoreGraphics.CGSizeMake
import platform.Foundation.NSRunLoop
import platform.Foundation.NSRunLoopCommonModes
import platform.QuartzCore.CADisplayLink
import platform.QuartzCore.CAMetalLayer
import ru.astrainteractive.scenekit.core.annotation.SceneKitPlatformApi
import ru.astrainteractive.scenekit.filamentapple.skf_engine_flush_and_wait
import ru.astrainteractive.scenekit.filamentapple.skf_swapchain_create
import ru.astrainteractive.scenekit.filamentapple.skf_swapchain_destroy
import kotlin.time.Duration

@SceneKitPlatformApi
public class MetalSceneTarget internal constructor(
    private val layer: CAMetalLayer,
    private val lane: RenderLane,
    private val runtime: SceneKitRuntime,
) {
    private var swapChain: CPointer<SKFSwapChain>? = null
    private var link: CADisplayLink? = null
    private var scene: SceneKitScene? = null
    private var width: Int = 0
    private var height: Int = 0
    private var isVisible: Boolean = true

    private fun updatePlayback() {
        val currentLink = link ?: return
        val hasDrawable = width > 0 && height > 0
        currentLink.paused = !isVisible || scene == null || !hasDrawable
    }

    public fun attach(newLink: CADisplayLink?) {
        lane.post {
            link?.invalidate()
            link = newLink
            scene?.core?.resumeDisplay()
            updatePlayback()
            newLink?.addToRunLoop(NSRunLoop.currentRunLoop, NSRunLoopCommonModes)
        }
    }

    public fun resize(drawableWidth: Int, drawableHeight: Int) {
        lane.post {
            width = drawableWidth
            height = drawableHeight
            layer.drawableSize = CGSizeMake(drawableWidth.toDouble(), drawableHeight.toDouble())
            scene?.core?.stage?.isStale = true
            updatePlayback()
        }
    }

    public fun updateVisibility(visible: Boolean) {
        lane.post {
            isVisible = visible
            updatePlayback()
        }
    }

    public fun show(newScene: SceneKitScene?) {
        lane.post {
            scene = newScene
            newScene?.core?.resumeDisplay()
            updatePlayback()
        }
    }

    public fun step(timestamp: Duration) {
        val core = scene?.core ?: return
        val chain = swapChain ?: return
        if (width <= 0 || height <= 0) return
        core.advance(timestamp)
        core.draw(
            swapChain = chain,
            width = width,
            height = height,
        )
    }

    public fun close() {
        lane.post {
            link?.invalidate()
            link = null
            scene = null
            val chain = swapChain ?: return@post
            skf_engine_flush_and_wait(runtime.engine)
            skf_swapchain_destroy(runtime.engine, chain)
            swapChain = null
        }
    }

    init {
        lane.post { swapChain = skf_swapchain_create(runtime.engine, layer) }
    }

    public fun interface Factory {
        public operator fun invoke(layer: CAMetalLayer): MetalSceneTarget
    }
}
