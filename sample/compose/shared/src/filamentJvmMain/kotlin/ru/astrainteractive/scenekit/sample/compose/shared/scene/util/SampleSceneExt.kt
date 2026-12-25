package ru.astrainteractive.scenekit.sample.compose.shared.scene.util

import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

private const val RESOURCES_ROOT = "composeResources/"

internal fun SampleScene.resolveBundlePath(): String {
    val uri = when (this) {
        SampleScene.WOOLGATHERING -> Res.getUri("files/scenekit/woolgathering.sks")
    }
    return RESOURCES_ROOT + uri.substringAfter(RESOURCES_ROOT)
}
