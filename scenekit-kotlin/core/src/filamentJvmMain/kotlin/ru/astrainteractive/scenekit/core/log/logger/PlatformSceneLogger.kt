package ru.astrainteractive.scenekit.core.log.logger

import ru.astrainteractive.scenekit.core.log.api.SceneLogger

public expect class PlatformSceneLogger() : SceneLogger {
    override fun info(tag: String, message: String)

    override fun warn(
        tag: String,
        message: String,
        t: Throwable?,
    )

    override fun error(
        tag: String,
        message: String,
        t: Throwable?,
    )
}
