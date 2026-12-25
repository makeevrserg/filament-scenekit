package ru.astrainteractive.scenekit.sample.compose.shared.scene.util

import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality

internal fun SceneQuality.toRenderSettings(): RenderSettings {
    val settings = when (this) {
        SceneQuality.AUTHORED -> RenderSettings.DEFAULT
        SceneQuality.MAX_QUALITY -> RenderSettings.MAX_QUALITY
        SceneQuality.BALANCED -> RenderSettings.BALANCED
        SceneQuality.PERFORMANCE -> RenderSettings.PERFORMANCE
        SceneQuality.BATTERY_SAVER -> RenderSettings.BATTERY_SAVER
    }
    return settings.copy(renderOnlyVisible = true)
}
