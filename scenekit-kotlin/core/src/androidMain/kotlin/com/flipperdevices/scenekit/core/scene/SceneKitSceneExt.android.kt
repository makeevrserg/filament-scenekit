package com.flipperdevices.scenekit.core.scene

import android.os.Looper
import android.view.SurfaceView
import android.view.TextureView

public val SceneKitScene.renderLooper: Looper get() = lane.thread.looper

public fun SceneKitScene.attach(view: TextureView, frameHeight: Int = 0, isVisible: Boolean = true): SceneViewBinding {
    return SceneSurfaceListener(
        scene = this,
        view = view,
        frameHeight = frameHeight,
        isVisible = isVisible,
    ).also(SceneViewBinding::start)
}

public fun SceneKitScene.attach(view: SurfaceView, frameHeight: Int = 0, isVisible: Boolean = true): SceneViewBinding {
    return SceneSurfaceHolderCallback(
        scene = this,
        view = view,
        frameHeight = frameHeight,
        isVisible = isVisible,
    ).also(SceneViewBinding::start)
}
