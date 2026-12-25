package ru.astrainteractive.scenekit.sample.compose.shared.controls.util

import org.jetbrains.compose.resources.StringResource
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_high_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_low_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_medium_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_scene_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_ultra_label

internal fun RenderSettings.Level?.toLabelResource(): StringResource {
    return when (this) {
        null -> Res.string.controls_option_scene_label
        RenderSettings.Level.LOW -> Res.string.controls_option_low_label
        RenderSettings.Level.MEDIUM -> Res.string.controls_option_medium_label
        RenderSettings.Level.HIGH -> Res.string.controls_option_high_label
        RenderSettings.Level.ULTRA -> Res.string.controls_option_ultra_label
    }
}
