package ru.astrainteractive.scenekit.core.log.memory

import ru.astrainteractive.scenekit.core.log.api.SceneLogger

public object NoOpSceneLogger : SceneLogger {
    override fun info(tag: String, message: String): Unit = Unit

    override fun warn(
        tag: String,
        message: String,
        t: Throwable?,
    ): Unit = Unit

    override fun error(
        tag: String,
        message: String,
        t: Throwable?,
    ): Unit = Unit
}
