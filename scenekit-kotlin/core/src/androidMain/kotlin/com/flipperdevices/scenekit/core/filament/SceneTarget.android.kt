package com.flipperdevices.scenekit.core.filament

import android.graphics.SurfaceTexture
import android.view.Surface
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.image.BitmapImageDecoder
import com.flipperdevices.scenekit.core.model.SceneRuntimeConfig
import com.flipperdevices.scenekit.core.runtime.RenderLane
import com.google.android.filament.Engine
import com.google.android.filament.Filament
import com.google.android.filament.SwapChain
import com.google.android.filament.Viewport

internal actual class SceneTarget actual constructor(
    folder: SceneFolder,
    config: SceneRuntimeConfig,
    lane: RenderLane,
) : AutoCloseable {
    private val engine = SceneStage.createEngine(Engine.Backend.DEFAULT, config.filamentWorkerThreads)
    actual val stage = SceneStage(engine, scalesInView = true)
    actual val renderer = SceneRenderer(stage, folder, BitmapImageDecoder)
    private var surfaceTexture: SurfaceTexture? = null
    private var surface: Surface? = null
    private var swapChain: SwapChain? = null

    fun bindSurface(texture: SurfaceTexture, width: Int, height: Int) {
        if (surfaceTexture !== texture) {
            unbindSurface()
            val created = Surface(texture)
            surfaceTexture = texture
            surface = created
            swapChain = engine.createSwapChain(created)
        }
        resizeSurface(width, height)
    }

    fun resizeSurface(width: Int, height: Int) {
        stage.view.viewport = Viewport(0, 0, width, height)
        if (height > 0) renderer.setAspect(width.toDouble() / height)
    }

    fun unbindSurface(texture: SurfaceTexture) {
        if (surfaceTexture === texture) unbindSurface()
    }

    fun releaseSurface(texture: SurfaceTexture) {
        unbindSurface(texture)
        texture.release()
    }

    actual fun draw(frameTimeNanos: Long) {
        val chain = swapChain ?: return
        if (stage.beginFrame(chain, frameTimeNanos)) {
            stage.renderer.render(stage.view)
            stage.renderer.endFrame()
        }
    }

    actual override fun close() {
        unbindSurface()
        renderer.close()
        stage.close()
        engine.destroy()
    }

    private fun unbindSurface() {
        swapChain?.let { chain ->
            engine.destroySwapChain(chain)
            engine.flushAndWait()
        }
        swapChain = null
        surface?.release()
        surface = null
        surfaceTexture = null
    }

    private companion object {
        init {
            Filament.init()
        }
    }
}
