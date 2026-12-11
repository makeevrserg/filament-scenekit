package com.flipperdevices.scenekit.core.scene

import android.graphics.SurfaceTexture
import android.view.TextureView

internal class SceneSurfaceListener(
    scene: SceneKitScene,
    private val view: TextureView,
    frameHeight: Int,
    isVisible: Boolean,
) : SceneViewBinding(scene, frameHeight, isVisible), TextureView.SurfaceTextureListener {
    override fun listen() {
        view.surfaceTextureListener = this
        if (!view.isAvailable) return
        val availableNanos = System.nanoTime()
        scene.runOnLane { scene.target.timing.markSurfaceAvailable(availableNanos) }
    }

    override fun bindAvailableSurface() {
        val texture = view.surfaceTexture?.takeIf { view.isAvailable } ?: return
        bind(texture, view.width, view.height)
    }

    override fun unbindSurface() {
        val texture = view.surfaceTexture ?: return
        scene.runOnLaneEvenClosed { scene.target.unbindSurface(texture) }
    }

    private fun bind(texture: SurfaceTexture, width: Int, height: Int) {
        if (!isBinding || width <= 0 || height <= 0) return
        val boundFrameHeight = selectFrameHeight(height)
        scene.runOnLane { scene.target.bindSurface(texture, width, height, boundFrameHeight, attachment) }
        scene.drawWhenLoaded()
    }

    override fun onSurfaceTextureAvailable(texture: SurfaceTexture, width: Int, height: Int) {
        if (!isBinding) return
        val availableNanos = System.nanoTime()
        scene.runOnLane { scene.target.timing.markSurfaceAvailable(availableNanos) }
        bind(texture, width, height)
    }

    override fun onSurfaceTextureSizeChanged(texture: SurfaceTexture, width: Int, height: Int) {
        bind(texture, width, height)
    }

    override fun onSurfaceTextureDestroyed(texture: SurfaceTexture): Boolean {
        scene.runOnLaneEvenClosed { scene.target.releaseSurface(texture) }
        return false
    }

    override fun onSurfaceTextureUpdated(texture: SurfaceTexture) {
        if (!isBinding || scene.target.isFrameShown.value) return
        val shownNanos = System.nanoTime()
        scene.runOnLane { scene.target.markFrameShown(shownNanos, attachment) }
    }
}
