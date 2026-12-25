package ru.astrainteractive.scenekit.sample.compose.shared.scene.model

import ru.astrainteractive.scenekit.core.model.RenderSettings

internal data class SceneControls(
    val isPlaying: Boolean,
    val renderSettings: RenderSettings,
    val restartCount: Int
)
