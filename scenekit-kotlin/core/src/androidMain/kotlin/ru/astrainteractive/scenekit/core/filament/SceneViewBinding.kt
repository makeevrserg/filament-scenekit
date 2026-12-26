package ru.astrainteractive.scenekit.core.filament

public abstract class SceneViewBinding internal constructor(
    public val scene: SceneKitScene,
    private var frameHeight: Int,
    private var viewportCropWidth: Int,
    private var viewportCropHeight: Int,
    private var isVisible: Boolean,
) {
    private var isDetached = false

    internal val attachment: Int = scene.target.latestViewAttachment + 1
    internal val isBinding: Boolean
        get() = !isDetached && attachment == scene.target.latestViewAttachment
    internal val currentViewportCropWidth: Int
        get() = viewportCropWidth
    internal val currentViewportCropHeight: Int
        get() = viewportCropHeight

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

    public fun updateViewportCrop(width: Int, height: Int) {
        val normalizedWidth = width.coerceAtLeast(0)
        val normalizedHeight = height.coerceAtLeast(0)
        if (normalizedWidth == viewportCropWidth && normalizedHeight == viewportCropHeight) return
        viewportCropWidth = normalizedWidth
        viewportCropHeight = normalizedHeight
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
