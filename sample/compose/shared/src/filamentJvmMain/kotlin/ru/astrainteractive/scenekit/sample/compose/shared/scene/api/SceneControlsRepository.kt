package ru.astrainteractive.scenekit.sample.compose.shared.scene.api

import kotlinx.coroutines.flow.StateFlow
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality

internal interface SceneControlsRepository {
    fun observeControls(scene: SampleScene): StateFlow<SceneControls>

    fun setPlaying(scene: SampleScene, isPlaying: Boolean)

    fun setQuality(scene: SampleScene, quality: SceneQuality)

    fun restart(scene: SampleScene)
}
