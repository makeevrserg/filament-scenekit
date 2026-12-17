package ru.astrainteractive.scenekit.appleui.view

import platform.UIKit.UIView

/**
 * Owns a `UIView` backed by a `CAMetalLayer`, which runs a display link while it is in a window.
 *
 * Create and use it on the main thread.
 */
public actual class SceneKitMetalView actual constructor() {
    private val hostView: MetalHostView = MetalHostView()

    /**
     * The view to add to a view hierarchy.
     */
    public val view: UIView get() = hostView

    /**
     * While `false`, the display link stays paused.
     */
    public actual var isRenderVisible: Boolean
        get() = hostView.frameTarget.isVisible
        set(value) {
            hostView.frameTarget.isVisible = value
        }

    /**
     * Drawable pixels per point; `null` follows the scale of the screen that shows the view.
     */
    public actual var pixelScale: Double?
        get() = hostView.pixelScale
        set(value) {
            hostView.pixelScale = value
        }

    public actual fun load(path: String) {
        hostView.frameTarget.load(path)
    }

    public actual fun play() {
        hostView.frameTarget.play()
    }

    public actual fun pause() {
        hostView.frameTarget.pause()
    }
}
