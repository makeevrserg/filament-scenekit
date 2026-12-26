package ru.astrainteractive.scenekit.core.filament

import android.os.Looper
import android.view.SurfaceView
import android.view.TextureView

public val SceneKitScene.renderLooper: Looper
    get() = lane.thread.looper

public fun SceneKitScene.attach(
    view: TextureView,
    frameHeight: Int = 0,
    isVisible: Boolean = true,
    viewportCropWidth: Int = 0,
    viewportCropHeight: Int = 0,
): SceneViewBinding {
    return TextureViewSceneBinding(
        scene = this,
        view = view,
        frameHeight = frameHeight,
        viewportCropWidth = viewportCropWidth.coerceAtLeast(0),
        viewportCropHeight = viewportCropHeight.coerceAtLeast(0),
        isVisible = isVisible,
    ).also(SceneViewBinding::start)
}

public fun SceneKitScene.attach(
    view: SurfaceView,
    frameHeight: Int = 0,
    isVisible: Boolean = true,
    viewportCropWidth: Int = 0,
    viewportCropHeight: Int = 0,
): SceneViewBinding {
    return SurfaceHolderSceneBinding(
        scene = this,
        view = view,
        frameHeight = frameHeight,
        viewportCropWidth = viewportCropWidth.coerceAtLeast(0),
        viewportCropHeight = viewportCropHeight.coerceAtLeast(0),
        isVisible = isVisible,
    ).also(SceneViewBinding::start)
}
