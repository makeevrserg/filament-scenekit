package ru.astrainteractive.scenekit.sample.compose.shared.scene.api

import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal interface SceneFolderRepository {
    fun resolveFolder(scene: SampleScene): SceneFolder

    fun saveCustomBundle(bytes: ByteArray): Result<Unit>
}
