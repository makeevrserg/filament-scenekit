package ru.astrainteractive.scenekit.tools.firstframe.di

import okio.FileSystem
import ru.astrainteractive.scenekit.core.di.SceneKitModule

internal class RootModule {
    val sceneKitModule = SceneKitModule()

    val firstFrameModule = FirstFrameModule(sceneKitModule, FileSystem.SYSTEM)
}
