package ru.astrainteractive.scenekit.sample.compose.shared.controls.util

import org.jetbrains.compose.resources.StringResource
import ru.astrainteractive.scenekit.core.model.RenderSettings
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_off_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_pcf_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_pcfd_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_pcss_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_scene_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_vsm_label

internal fun RenderSettings.Shadows?.toLabelResource(): StringResource {
    return when (this) {
        null -> Res.string.controls_option_scene_label
        RenderSettings.Shadows.OFF -> Res.string.controls_option_off_label
        RenderSettings.Shadows.PCF -> Res.string.controls_option_pcf_label
        RenderSettings.Shadows.VSM -> Res.string.controls_option_vsm_label
        RenderSettings.Shadows.PCSS -> Res.string.controls_option_pcss_label
        RenderSettings.Shadows.PCFD -> Res.string.controls_option_pcfd_label
    }
}
