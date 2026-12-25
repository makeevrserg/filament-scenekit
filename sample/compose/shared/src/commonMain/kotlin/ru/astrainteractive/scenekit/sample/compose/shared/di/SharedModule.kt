package ru.astrainteractive.scenekit.sample.compose.shared.di

import com.arkivanov.decompose.ComponentContext
import okio.FileSystem
import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.sample.compose.shared.root.component.DefaultRootComponent
import ru.astrainteractive.scenekit.sample.compose.shared.root.component.RootComponent

public class SharedModule(fileSystem: FileSystem) {
    private val sceneKitModule = SceneKitModule()
    private val sceneModule = SceneModule(sceneKitModule = sceneKitModule, fileSystem = fileSystem)

    public fun buildRootComponent(componentContext: ComponentContext): RootComponent {
        return DefaultRootComponent(
            componentContext = componentContext,
            sceneFeatureFactory = sceneModule.sceneFeatureFactory,
            controlsRepository = sceneModule.sceneControlsRepository
        )
    }

    public fun close() {
        sceneKitModule.runtime.close()
    }
}
