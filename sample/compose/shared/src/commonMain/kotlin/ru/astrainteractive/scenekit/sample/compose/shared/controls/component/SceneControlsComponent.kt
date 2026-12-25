package ru.astrainteractive.scenekit.sample.compose.shared.controls.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import com.arkivanov.decompose.ComponentContext
import ru.astrainteractive.scenekit.sample.compose.shared.controls.composable.SceneControlsDialogComposable
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class SceneControlsComponent(
    componentContext: ComponentContext,
    private val scene: SampleScene,
    private val controlsRepository: SceneControlsRepository,
    private val onDismissedCallback: OnDismissedCallback
) : ComponentContext by componentContext {
    private val controls = controlsRepository.observeControls(scene)

    @Composable
    fun Render(modifier: Modifier) {
        val sceneControls by controls.collectAsState()
        SceneControlsDialogComposable(
            controls = sceneControls,
            onPlayingChange = { isPlaying -> controlsRepository.setPlaying(scene, isPlaying) },
            onRenderSettingsChange = { renderSettings ->
                controlsRepository.setRenderSettings(scene, renderSettings)
            },
            onRestartClick = { controlsRepository.restart(scene) },
            onDismissRequest = onDismissedCallback::invoke,
            modifier = modifier
        )
    }

    fun interface OnDismissedCallback {
        operator fun invoke()
    }
}
