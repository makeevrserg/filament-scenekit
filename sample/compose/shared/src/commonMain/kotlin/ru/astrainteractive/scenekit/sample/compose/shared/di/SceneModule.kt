package ru.astrainteractive.scenekit.sample.compose.shared.di

import okio.FileSystem
import okio.Path
import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.sample.compose.shared.catalog.feature.CatalogFeature
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.feature.SceneFeature
import ru.astrainteractive.scenekit.sample.compose.shared.scene.memory.InMemorySceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene
import ru.astrainteractive.scenekit.sample.compose.shared.scene.okio.OkioSceneFolderRepository

internal class SceneModule(
    private val sceneKitModule: SceneKitModule,
    assetFileSystem: FileSystem,
    storageFileSystem: FileSystem,
    storageDirectory: Path,
    private val logger: SceneLogger
) {
    private val sceneFolderRepository = OkioSceneFolderRepository(
        assetFileSystem = assetFileSystem,
        storageFileSystem = storageFileSystem,
        storageDirectory = storageDirectory
    )
    val sceneControlsRepository: SceneControlsRepository = InMemorySceneControlsRepository()
    val sceneFeatureFactory = SceneFeature.Factory(::buildSceneFeature)
    val catalogFeatureFactory = CatalogFeature.Factory(::buildCatalogFeature)

    private fun buildSceneFeature(sampleScene: SampleScene): SceneFeature {
        return SceneFeature(
            sampleScene = sampleScene,
            runtime = sceneKitModule.runtime,
            sceneFolderRepository = sceneFolderRepository,
            controlsRepository = sceneControlsRepository,
            logger = logger
        )
    }

    private fun buildCatalogFeature(): CatalogFeature {
        return CatalogFeature(sceneFolderRepository = sceneFolderRepository, logger = logger)
    }
}
