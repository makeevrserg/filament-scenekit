package ru.astrainteractive.scenekit.core.filament

public abstract class SceneViewBinding internal constructor(
    public val scene: SceneKitScene,
    private var frameHeight: Int,
    private var isVisible: Boolean,
) {
    private var isDetached = false

    internal val attachment: Int = scene.target.latestViewAttachment + 1
    internal val isBinding: Boolean
        get() = !isDetached && attachment == scene.target.latestViewAttachment

    internal abstract fun listen()

    internal abstract fun bindAvailableSurface()

    internal abstract fun unbindSurface()

    internal fun selectFrameHeight(surfaceHeight: Int): Int {
        return frameHeight.takeIf { height -> height >= surfaceHeight } ?: surfaceHeight
    }

    internal fun start() {
        scene.target.attachView(attachment)
        scene.setVisible(isVisible)
        listen()
        bindAvailableSurface()
    }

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
}
