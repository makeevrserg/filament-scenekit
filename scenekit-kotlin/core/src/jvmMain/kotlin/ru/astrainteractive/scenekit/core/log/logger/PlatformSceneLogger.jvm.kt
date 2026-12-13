package ru.astrainteractive.scenekit.core.log.logger

import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import java.util.logging.Level
import java.util.logging.Logger as JulLogger

public actual class PlatformSceneLogger actual constructor() : SceneLogger {
    actual override fun info(tag: String, message: String) {
        JulLogger.getLogger(tag).info(message)
    }

    actual override fun warn(
        tag: String,
        message: String,
        t: Throwable?,
    ) {
        JulLogger.getLogger(tag).log(
            Level.WARNING,
            message,
            t,
        )
    }

    actual override fun error(
        tag: String,
        message: String,
        t: Throwable?,
    ) {
        JulLogger.getLogger(tag).log(
            Level.SEVERE,
            message,
            t,
        )
    }
}
