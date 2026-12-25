package ru.astrainteractive.scenekit.sample.compose.shared.controls.util

import org.jetbrains.compose.resources.StringResource
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_authored_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_balanced_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_battery_saver_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_max_label
import ru.astrainteractive.scenekit.sample.compose.shared.resources.controls_quality_performance_label
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SceneQuality

internal fun SceneQuality.toLabelResource(): StringResource {
    return when (this) {
        SceneQuality.AUTHORED -> Res.string.controls_quality_authored_label
        SceneQuality.MAX_QUALITY -> Res.string.controls_quality_max_label
        SceneQuality.BALANCED -> Res.string.controls_quality_balanced_label
        SceneQuality.PERFORMANCE -> Res.string.controls_quality_performance_label
        SceneQuality.BATTERY_SAVER -> Res.string.controls_quality_battery_saver_label
    }
}
