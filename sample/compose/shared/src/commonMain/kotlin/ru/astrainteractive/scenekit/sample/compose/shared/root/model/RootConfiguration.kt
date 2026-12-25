package ru.astrainteractive.scenekit.sample.compose.shared.root.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

@Serializable
internal sealed interface RootConfiguration {
    @Serializable
    data object Catalog : RootConfiguration

    @Serializable
    data class Viewer(
        @SerialName("scene")
        val scene: SampleScene
    ) : RootConfiguration
}
