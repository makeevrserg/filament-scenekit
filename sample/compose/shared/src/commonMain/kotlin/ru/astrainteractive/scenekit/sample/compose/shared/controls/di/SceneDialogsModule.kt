package ru.astrainteractive.scenekit.sample.compose.shared.controls.di

import com.arkivanov.decompose.ComponentContext
import ru.astrainteractive.scenekit.sample.compose.shared.controls.component.DefaultSceneDialogsComponent
import ru.astrainteractive.scenekit.sample.compose.shared.controls.component.SceneControlsComponent
import ru.astrainteractive.scenekit.sample.compose.shared.controls.component.SceneDialogsComponent
import ru.astrainteractive.scenekit.sample.compose.shared.di.SceneModule
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class SceneDialogsModule(
    private val sceneModule: SceneModule
) {
    val sceneDialogsComponentFactory = SceneDialogsComponent.Factory(::buildSceneDialogsComponent)

    private fun buildSceneControlsComponent(
        componentContext: ComponentContext,
        scene: SampleScene,
        onDismissedCallback: SceneControlsComponent.OnDismissedCallback
    ): SceneControlsComponent {
        return SceneControlsComponent(
            componentContext = componentContext,
            scene = scene,
            controlsRepository = sceneModule.sceneControlsRepository,
            onDismissedCallback = onDismissedCallback
        )
    }

    private fun buildSceneDialogsComponent(componentContext: ComponentContext): SceneDialogsComponent {
        return DefaultSceneDialogsComponent(
            componentContext = componentContext,
            sceneControlsComponentFactory = ::buildSceneControlsComponent
        )
    }
}
