package ru.astrainteractive.scenekit.godot.logger

import ru.astrainteractive.scenekit.core.log.api.SceneLogger

internal class WarningSceneLogger(logger: SceneLogger) : SceneLogger by logger {
    override fun info(tag: String, message: String) = Unit
}
