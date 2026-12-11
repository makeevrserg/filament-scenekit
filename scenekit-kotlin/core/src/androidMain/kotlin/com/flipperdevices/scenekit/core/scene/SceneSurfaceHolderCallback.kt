package com.flipperdevices.scenekit.core.scene

import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import kotlinx.coroutines.runBlocking

internal class SceneSurfaceHolderCallback(
    scene: SceneKitScene,
    private val view: SurfaceView,
    frameHeight: Int,
    isVisible: Boolean,
) : SceneViewBinding(scene, frameHeight, isVisible), SurfaceHolder.Callback {
    override fun listen() {
        view.holder.addCallback(this)
    }

    override fun bindAvailableSurface() {
        val holder = view.holder
        if (!holder.surface.isValid) return
        val frame = holder.surfaceFrame
        bind(holder.surface, frame.width(), frame.height())
    }

    override fun unbindSurface() {
        view.holder.removeCallback(this)
        unbindAndWait(view.holder.surface)
    }

    private fun bind(surface: Surface, width: Int, height: Int) {
        if (!isBinding || width <= 0 || height <= 0) return
        val boundFrameHeight = selectFrameHeight(height)
        scene.runOnLane { scene.target.bindSurface(surface, width, height, boundFrameHeight, attachment) }
        scene.drawWhenLoaded()
    }

    private fun unbindAndWait(surface: Surface) {
        val unbinding = scene.runOnLaneEvenClosed { scene.target.unbindSurface(surface) }
        runBlocking { unbinding.join() }
    }

    override fun surfaceCreated(holder: SurfaceHolder) {
        if (!isBinding) return
        val availableNanos = System.nanoTime()
        scene.runOnLane { scene.target.timing.markSurfaceAvailable(availableNanos) }
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        bind(holder.surface, width, height)
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        unbindAndWait(holder.surface)
    }
}
