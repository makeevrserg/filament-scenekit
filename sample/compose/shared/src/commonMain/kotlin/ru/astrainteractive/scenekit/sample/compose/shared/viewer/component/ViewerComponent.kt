package ru.astrainteractive.scenekit.sample.compose.shared.viewer.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import com.arkivanov.decompose.childContext
import com.arkivanov.essenty.instancekeeper.getOrCreate
import ru.astrainteractive.scenekit.sample.compose.shared.controls.component.SceneDialogsComponent
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.feature.SceneFeature
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.viewer.composable.ViewerScreenComposable

internal class ViewerComponent(
    componentContext: ComponentContext,
    private val sampleScene: SampleScene,
    sceneFeatureFactory: SceneFeature.Factory,
    controlsRepository: SceneControlsRepository,
    private val onBackCallback: OnBackCallback
) : ComponentContext by componentContext {
    private val sceneFeature = instanceKeeper.getOrCreate { sceneFeatureFactory.invoke(sampleScene) }
    private val sceneDialogsComponent = SceneDialogsComponent(
        componentContext = childContext("SceneDialogs"),
        controlsRepository = controlsRepository
    )

    @Composable
    fun Render(modifier: Modifier) {
        val sceneState by sceneFeature.state.collectAsState()
        ViewerScreenComposable(
            sampleScene = sampleScene,
            state = sceneState,
            onBackClick = onBackCallback::invoke,
            onControlsClick = { sceneDialogsComponent.showControls(sampleScene) },
            modifier = modifier,
            dialogContent = { sceneDialogsComponent.Render(Modifier) }
        )
    }

    fun interface OnBackCallback {
        operator fun invoke()
    }
}
