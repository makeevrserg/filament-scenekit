package ru.astrainteractive.scenekit.sample.compose.shared.viewer.di

import com.arkivanov.decompose.ComponentContext
import ru.astrainteractive.scenekit.sample.compose.shared.controls.di.SceneDialogsModule
import ru.astrainteractive.scenekit.sample.compose.shared.di.SceneModule
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.viewer.component.ViewerComponent

internal class ViewerModule(
    private val sceneModule: SceneModule,
    private val sceneDialogsModule: SceneDialogsModule
) {
    val viewerComponentFactory = ViewerComponent.Factory(::buildViewerComponent)

    private fun buildViewerComponent(
        componentContext: ComponentContext,
        sampleScene: SampleScene,
        onBackCallback: ViewerComponent.OnBackCallback
    ): ViewerComponent {
        return ViewerComponent(
            componentContext = componentContext,
            sampleScene = sampleScene,
            sceneFeatureFactory = sceneModule.sceneFeatureFactory,
            sceneDialogsComponentFactory = sceneDialogsModule.sceneDialogsComponentFactory,
            onBackCallback = onBackCallback
        )
    }
}
