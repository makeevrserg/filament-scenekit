package com.flipperdevices.scenekit.core.scene

import android.graphics.SurfaceTexture
import android.view.TextureView

internal class SceneSurfaceListener(private val scene: SceneKitScene) : TextureView.SurfaceTextureListener {
    override fun onSurfaceTextureAvailable(texture: SurfaceTexture, width: Int, height: Int) {
        scene.runOnLane { scene.target.bindSurface(texture, width, height) }
    }

    override fun onSurfaceTextureSizeChanged(texture: SurfaceTexture, width: Int, height: Int) {
        scene.runOnLane { scene.target.bindSurface(texture, width, height) }
    }

    override fun onSurfaceTextureDestroyed(texture: SurfaceTexture): Boolean {
        scene.runOnLaneEvenClosed { scene.target.releaseSurface(texture) }
        return false
    }

    override fun onSurfaceTextureUpdated(texture: SurfaceTexture) = Unit
}
