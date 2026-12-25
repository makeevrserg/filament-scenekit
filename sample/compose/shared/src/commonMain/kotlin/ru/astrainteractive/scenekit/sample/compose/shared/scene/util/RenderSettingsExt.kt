package ru.astrainteractive.scenekit.sample.compose.shared.scene.util

import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality

internal fun RenderSettings.findSceneQuality(): SceneQuality? {
    return SceneQuality.entries.firstOrNull { quality -> quality.toRenderSettings() == this }
}
