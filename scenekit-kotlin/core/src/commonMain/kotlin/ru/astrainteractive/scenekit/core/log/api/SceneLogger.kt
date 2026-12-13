package ru.astrainteractive.scenekit.core.log.api

public interface SceneLogger {
    public fun info(tag: String, message: String)

    public fun warn(
        tag: String,
        message: String,
        t: Throwable? = null,
    )

    public fun error(
        tag: String,
        message: String,
        t: Throwable? = null,
    )
}
