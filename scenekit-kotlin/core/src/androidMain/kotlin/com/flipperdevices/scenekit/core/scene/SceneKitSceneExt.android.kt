package com.flipperdevices.scenekit.core.scene

import android.view.TextureView

public fun SceneKitScene.attach(view: TextureView) {
    view.surfaceTextureListener = SceneSurfaceListener(this)
    val texture = view.surfaceTexture?.takeIf { view.isAvailable } ?: return
    val width = view.width
    val height = view.height
    runOnLane { target.bindSurface(texture, width, height) }
}

public fun SceneKitScene.detach(view: TextureView) {
    val texture = view.surfaceTexture ?: return
    runOnLaneEvenClosed { target.unbindSurface(texture) }
}
