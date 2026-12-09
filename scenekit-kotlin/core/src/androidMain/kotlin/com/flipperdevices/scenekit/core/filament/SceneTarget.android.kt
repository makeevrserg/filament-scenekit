package com.flipperdevices.scenekit.core.filament

import android.view.Surface
import android.view.TextureView
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.image.BitmapImageDecoder
import com.google.android.filament.Engine
import com.google.android.filament.Filament
import com.google.android.filament.SwapChain
import com.google.android.filament.Viewport
import com.google.android.filament.android.UiHelper


internal actual class SceneTarget actual constructor(folder: SceneFolder) : AutoCloseable {
    private val engine = SceneStage.createEngine(Engine.Backend.DEFAULT)
    actual val stage = SceneStage(engine, scalesInView = true)
    actual val renderer = SceneRenderer(stage, folder, BitmapImageDecoder)
    private val surfaces = UiHelper(UiHelper.ContextErrorPolicy.DONT_CHECK)
    private var surface: Surface? = null
    private var swapChain: SwapChain? = null
    private var attachedView: TextureView? = null

    init {
        surfaces.renderCallback = object : UiHelper.RendererCallback {
            override fun onNativeWindowChanged(surface: Surface) {
                this@SceneTarget.surface = surface
                createSwapChain(surface)
            }

            override fun onDetachedFromSurface() {
                surface = null
                destroySwapChain()
            }

            override fun onResized(width: Int, height: Int) {
                surface?.let(::createSwapChain)
                stage.view.viewport = Viewport(0, 0, width, height)
                if (height > 0) renderer.setAspect(width.toDouble() / height)
            }
        }
    }

    fun attach(view: TextureView) {
        attachedView = view
        surfaces.attachTo(view)
    }

    fun detach(view: TextureView) {
        if (attachedView !== view) return
        attachedView = null
        surfaces.detach()
    }

    actual fun draw(frameTimeNanos: Long) {
        val chain = swapChain ?: return
        if (stage.beginFrame(chain, frameTimeNanos)) {
            stage.renderer.render(stage.view)
            stage.renderer.endFrame()
        }
    }

    actual override fun close() {
        surfaces.detach()
        renderer.close()
        stage.close()
        engine.destroy()
    }

    private fun createSwapChain(surface: Surface) {
        destroySwapChain()
        swapChain = engine.createSwapChain(surface, surfaces.swapChainFlags)
    }

    private fun destroySwapChain() {
        swapChain?.let { chain ->
            engine.destroySwapChain(chain)
            engine.flushAndWait()
        }
        swapChain = null
    }

    private companion object {
        init {
            Filament.init()
        }
    }
}
