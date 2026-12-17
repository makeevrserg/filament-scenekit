package ru.astrainteractive.scenekit.appleui.view

public expect class SceneKitMetalView {
    public var isRenderVisible: Boolean

    public var pixelScale: Double?

    public fun load(path: String)

    public fun play()

    public fun pause()

    public fun interface Factory {
        public operator fun invoke(): SceneKitMetalView
    }
}
