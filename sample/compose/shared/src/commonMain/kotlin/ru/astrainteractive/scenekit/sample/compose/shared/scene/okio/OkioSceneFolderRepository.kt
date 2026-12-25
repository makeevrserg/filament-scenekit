package ru.astrainteractive.scenekit.sample.compose.shared.scene.okio

import okio.FileSystem
import okio.Path
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.sample.compose.shared.resources.Res
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneFolderRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class OkioSceneFolderRepository(
    private val assetFileSystem: FileSystem,
    private val storageFileSystem: FileSystem,
    private val storageDirectory: Path
) : SceneFolderRepository {
    private val customBundlePath = storageDirectory / "custom.sks"

    override fun resolveFolder(scene: SampleScene): SceneFolder {
        return when (scene) {
            SampleScene.WOOLGATHERING -> {
                val uri = Res.getUri("files/scenekit/woolgathering.sks")
                val assetPath = RESOURCES_ROOT + uri.substringAfter(RESOURCES_ROOT)
                SceneFolder(assetFileSystem, assetPath.toPath())
            }
            SampleScene.CUSTOM -> SceneFolder(storageFileSystem, customBundlePath)
        }
    }

    override fun saveCustomBundle(bytes: ByteArray): Result<Unit> {
        val partialPath = storageDirectory / "custom.sks.part"
        return runCatching {
            storageFileSystem.createDirectories(storageDirectory)
            storageFileSystem.write(partialPath) { write(bytes) }
            storageFileSystem.atomicMove(partialPath, customBundlePath)
        }
    }

    private companion object {
        const val RESOURCES_ROOT = "composeResources/"
    }
}
