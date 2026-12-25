package ru.astrainteractive.scenekit.sample.compose.shared.di

import okio.FileSystem
import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.sample.compose.shared.scene.api.SceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.feature.SceneFeature
import ru.astrainteractive.scenekit.sample.compose.shared.scene.memory.InMemorySceneControlsRepository
import ru.astrainteractive.scenekit.sample.compose.shared.scene.model.SampleScene

internal class SceneModule(
    private val sceneKitModule: SceneKitModule,
    private val fileSystem: FileSystem,
    private val logger: SceneLogger
) {
    val sceneControlsRepository: SceneControlsRepository = InMemorySceneControlsRepository()
    val sceneFeatureFactory = SceneFeature.Factory(::buildSceneFeature)

    private fun buildSceneFeature(sampleScene: SampleScene): SceneFeature {
        return SceneFeature(
            sampleScene = sampleScene,
            runtime = sceneKitModule.runtime,
            fileSystem = fileSystem,
            controlsRepository = sceneControlsRepository,
            logger = logger
        )
    }
}
