package ru.astrainteractive.scenekit.appleui.di

import ru.astrainteractive.scenekit.appleui.view.SceneKitMetalView

internal expect class MetalViewModule(uiModule: SceneKitUiModule) {
    val metalView: SceneKitMetalView
}
