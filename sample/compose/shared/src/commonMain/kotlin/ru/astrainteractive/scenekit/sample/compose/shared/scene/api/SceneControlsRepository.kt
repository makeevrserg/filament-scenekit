package ru.astrainteractive.scenekit.sample.compose.shared.scene.api

import kotlinx.coroutines.flow.StateFlow
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneControls

internal interface SceneControlsRepository {
    fun observeControls(scene: SampleScene): StateFlow<SceneControls>

    fun setPlaying(scene: SampleScene, isPlaying: Boolean)

    fun setRenderSettings(scene: SampleScene, renderSettings: RenderSettings)

    fun restart(scene: SampleScene)
}
