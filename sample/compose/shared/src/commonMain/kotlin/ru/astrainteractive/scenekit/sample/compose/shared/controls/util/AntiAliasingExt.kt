package ru.astrainteractive.scenekit.sample.compose.shared.controls.util

import org.jetbrains.compose.resources.StringResource
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_fxaa_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_off_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_scene_label

internal fun RenderSettings.AntiAliasing?.toLabelResource(): StringResource {
    return when (this) {
        null -> Res.string.controls_option_scene_label
        RenderSettings.AntiAliasing.NONE -> Res.string.controls_option_off_label
        RenderSettings.AntiAliasing.FXAA -> Res.string.controls_option_fxaa_label
    }
}
