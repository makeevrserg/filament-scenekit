package ru.astrainteractive.scenekit.appleui.view

import platform.AppKit.NSView

public actual class SceneKitMetalView internal constructor(private val hostView: MetalHostView) {
    public val view: NSView get() = hostView

    public actual var isRenderVisible: Boolean
        get() = hostView.frameTarget.isVisible
        set(value) {
            hostView.frameTarget.isVisible = value
        }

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

    public actual fun interface Factory {
        public actual operator fun invoke(): SceneKitMetalView
    }
}
