package ru.astrainteractive.scenekit.godot.di

import ru.astrainteractive.scenekit.core.di.SceneKitModule
import ru.astrainteractive.scenekit.core.filament.SceneKitRuntime
import ru.astrainteractive.scenekit.core.log.logger.PlatformSceneLogger
import ru.astrainteractive.scenekit.godot.logger.WarningSceneLogger

internal class EmbeddedSceneModule {
    private val sceneKitModule = SceneKitModule(logger = WarningSceneLogger(PlatformSceneLogger()))

    val runtime: SceneKitRuntime = sceneKitModule.runtime
}
