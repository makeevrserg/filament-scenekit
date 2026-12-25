package ru.astrainteractive.scenekit.sample.compose.shared.scene.model

import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.memory.MeadowMemory

internal data class SceneState(
    val controls: SceneControls,
    val scene: SceneKitScene?,
    val meadowMemory: MeadowMemory,
    val isFrameShown: Boolean,
    val isFailed: Boolean
) {
    val isLoading: Boolean = !isFrameShown && !isFailed
}
