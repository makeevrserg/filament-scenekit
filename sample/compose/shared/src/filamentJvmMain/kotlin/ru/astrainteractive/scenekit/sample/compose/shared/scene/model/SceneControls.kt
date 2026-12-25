package ru.astrainteractive.scenekit.sample.compose.shared.scene.model

internal data class SceneControls(
    val isPlaying: Boolean,
    val quality: SceneQuality,
    val restartCount: Int
)
