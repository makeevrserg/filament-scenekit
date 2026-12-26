package ru.astrainteractive.scenekit.tools.firstframe.di

import okio.FileSystem
import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.tools.firstframe.filament.FilamentSceneLoader
import ru.astrainteractive.scenekit.tools.firstframe.imageio.ImageIoFrameImageWriter
import ru.astrainteractive.scenekit.tools.firstframe.usecase.ExportFirstFrameUseCase

internal class FirstFrameModule(sceneKitModule: SceneKitModule, fileSystem: FileSystem) {
    val exportFirstFrameUseCase = ExportFirstFrameUseCase(
        sceneLoader = FilamentSceneLoader(sceneKitModule.runtime, fileSystem),
        frameImageWriter = ImageIoFrameImageWriter(fileSystem)
    )
}
