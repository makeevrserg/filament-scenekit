package ru.astrainteractive.scenekit.sample.compose.shared.controls.util

import org.jetbrains.compose.resources.StringResource
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_off_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_on_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_option_scene_label

internal fun Boolean?.toLabelResource(): StringResource {
    return when (this) {
        null -> Res.string.controls_option_scene_label
        true -> Res.string.controls_option_on_label
        false -> Res.string.controls_option_off_label
    }
}
