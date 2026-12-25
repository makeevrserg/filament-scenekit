package ru.astrainteractive.scenekit.sample.compose.shared.di

import com.arkivanov.decompose.ComponentContext
import okio.FileSystem
import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.di.CatalogModule
import ru.astrainteractive.scenekit.sample.compose.shared.controls.di.SceneDialogsModule
import ru.astrainteractive.scenekit.sample.compose.shared.root.component.DefaultRootComponent
import ru.astrainteractive.scenekit.sample.compose.shared.root.component.RootComponent
import ru.astrainteractive.scenekit.sample.compose.shared.viewer.di.ViewerModule

public class SharedModule(fileSystem: FileSystem) {
    private val sceneKitModule = SceneKitModule()
    private val sceneModule = SceneModule(sceneKitModule = sceneKitModule, fileSystem = fileSystem)
    private val catalogModule = CatalogModule()
    private val sceneDialogsModule = SceneDialogsModule(sceneModule)
    private val viewerModule = ViewerModule(sceneModule = sceneModule, sceneDialogsModule = sceneDialogsModule)

    public fun buildRootComponent(componentContext: ComponentContext): RootComponent {
        return DefaultRootComponent(
            componentContext = componentContext,
            catalogComponentFactory = catalogModule.catalogComponentFactory,
            viewerComponentFactory = viewerModule.viewerComponentFactory
        )
    }

    public fun close() {
        sceneKitModule.runtime.close()
    }
}
