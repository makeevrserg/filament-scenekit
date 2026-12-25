package ru.astrainteractive.scenekit.sample.compose.shared.util

import org.jetbrains.compose.resources.StringResource
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.scene_custom_desc
import ru.astrainteractive.scenekit.sample.compose.shared.resources.scene_custom_title
import ru.astrainteractive.scenekit.sample.compose.shared.resources.scene_woolgathering_desc
import ru.astrainteractive.scenekit.sample.compose.shared.resources.scene_woolgathering_title
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal fun SampleScene.toTitleResource(): StringResource {
    return when (this) {
        SampleScene.WOOLGATHERING -> Res.string.scene_woolgathering_title
        SampleScene.CUSTOM -> Res.string.scene_custom_title
    }
}

internal fun SampleScene.toDescriptionResource(): StringResource {
    return when (this) {
        SampleScene.WOOLGATHERING -> Res.string.scene_woolgathering_desc
        SampleScene.CUSTOM -> Res.string.scene_custom_desc
    }
}
