package ru.astrainteractive.scenekit.appleui.di

import platform.QuartzCore.CAMetalLayer
import ru.astrainteractive.scenekit.appleui.view.MetalHostView
import ru.astrainteractive.scenekit.appleui.view.SceneKitMetalView

internal actual class MetalViewModule actual constructor(uiModule: SceneKitUiModule) {
    private val hostView: MetalHostView = MetalHostView(
        metalLayer = CAMetalLayer(),
        frameTargetFactory = uiModule.frameTargetFactory,
    )

    actual val metalView: SceneKitMetalView = SceneKitMetalView(hostView)
}
