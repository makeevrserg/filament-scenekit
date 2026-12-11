package com.flipperdevices.scenekit.core.scene

public abstract class SceneViewBinding internal constructor(
    public val scene: SceneKitScene,
    private var frameHeight: Int,
    private var isVisible: Boolean,
) {
    internal val attachment: Int = scene.target.latestViewAttachment + 1
    private var isDetached = false
    internal val isBinding: Boolean get() = !isDetached && attachment == scene.target.latestViewAttachment

    public fun updateFrameHeight(height: Int) {
        if (height == frameHeight) return
        frameHeight = height
        bindAvailableSurface()
    }

    public fun updateVisibility(isVisible: Boolean) {
        this.isVisible = isVisible
        if (isBinding) scene.setVisible(isVisible)
    }

    public fun detach() {
        if (isBinding) scene.setVisible(true)
        isDetached = true
        unbindSurface()
    }

    internal fun start() {
        scene.target.attachView(attachment)
        scene.setVisible(isVisible)
        listen()
        bindAvailableSurface()
    }

    internal fun selectFrameHeight(surfaceHeight: Int): Int = frameHeight.takeIf { height -> height >= surfaceHeight } ?: surfaceHeight

    internal abstract fun listen()

    internal abstract fun bindAvailableSurface()

    internal abstract fun unbindSurface()
}
