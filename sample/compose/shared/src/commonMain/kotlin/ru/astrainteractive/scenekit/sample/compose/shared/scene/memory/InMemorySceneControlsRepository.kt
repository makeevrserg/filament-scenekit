package ru.astrainteractive.scenekit.sample.compose.shared.scene.memory

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality
import ru.astrainteractive.scenekit.sample.compose.shared.scene.util.toRenderSettings

internal class InMemorySceneControlsRepository : SceneControlsRepository {
    private val controlsFlows = SampleScene.entries.associateWith { _ ->
        MutableStateFlow(
            SceneControls(
                isPlaying = true,
                renderSettings = SceneQuality.AUTHORED.toRenderSettings(),
                restartCount = 0
            )
        )
    }

    override fun observeControls(scene: SampleScene): StateFlow<SceneControls> {
        return controlsFlows.getValue(scene).asStateFlow()
    }

    override fun setPlaying(scene: SampleScene, isPlaying: Boolean) {
        controlsFlows.getValue(scene).update { controls -> controls.copy(isPlaying = isPlaying) }
    }

    override fun setRenderSettings(scene: SampleScene, renderSettings: RenderSettings) {
        controlsFlows.getValue(scene).update { controls -> controls.copy(renderSettings = renderSettings) }
    }

    override fun restart(scene: SampleScene) {
        controlsFlows.getValue(scene).update { controls -> controls.copy(restartCount = controls.restartCount + 1) }
    }
}
