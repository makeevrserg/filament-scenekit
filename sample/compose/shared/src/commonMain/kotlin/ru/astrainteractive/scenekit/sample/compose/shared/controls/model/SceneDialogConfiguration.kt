package ru.astrainteractive.scenekit.sample.compose.shared.controls.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

@Serializable
internal data class SceneDialogConfiguration(
    @SerialName("scene")
    val scene: SampleScene
)
