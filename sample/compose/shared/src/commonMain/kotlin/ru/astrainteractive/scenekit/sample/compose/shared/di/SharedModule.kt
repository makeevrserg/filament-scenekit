package ru.astrainteractive.scenekit.sample.compose.shared.di

import com.arkivanov.decompose.ComponentContext
import okio.FileSystem
import okio.Path
import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.core.log.logger.PlatformSceneLogger
import ru.astrainteractive.scenekit.sample.compose.shared.root.component.DefaultRootComponent
import ru.astrainteractive.scenekit.sample.compose.shared.root.component.RootComponent

class SharedModule(
    assetFileSystem: FileSystem,
    storageFileSystem: FileSystem,
    storageDirectory: Path
) {
    private val logger = PlatformSceneLogger()
    private val sceneKitModule = SceneKitModule(logger = logger)
    private val sceneModule = SceneModule(
        sceneKitModule = sceneKitModule,
        assetFileSystem = assetFileSystem,
        storageFileSystem = storageFileSystem,
        storageDirectory = storageDirectory,
        logger = logger
    )

    fun buildRootComponent(componentContext: ComponentContext): RootComponent {
        return DefaultRootComponent(
            componentContext = componentContext,
            catalogFeatureFactory = sceneModule.catalogFeatureFactory,
            sceneFeatureFactory = sceneModule.sceneFeatureFactory,
            controlsRepository = sceneModule.sceneControlsRepository
        )
    }

    fun close() {
        sceneKitModule.runtime.close()
    }
}
