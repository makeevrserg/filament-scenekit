package ru.astrainteractive.scenekit.sample.compose.shared.scene.memory

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality

internal class InMemorySceneControlsRepository : SceneControlsRepository {
    private val controlsFlows = SampleScene.entries.associateWith { _ ->
        MutableStateFlow(
            SceneControls(
                isPlaying = true,
                quality = SceneQuality.AUTHORED,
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

    override fun setQuality(scene: SampleScene, quality: SceneQuality) {
        controlsFlows.getValue(scene).update { controls -> controls.copy(quality = quality) }
    }

    override fun restart(scene: SampleScene) {
        controlsFlows.getValue(scene).update { controls -> controls.copy(restartCount = controls.restartCount + 1) }
    }
}
