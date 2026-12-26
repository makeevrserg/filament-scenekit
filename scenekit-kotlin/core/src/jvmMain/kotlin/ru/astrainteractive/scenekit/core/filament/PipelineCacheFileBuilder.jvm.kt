package ru.astrainteractive.scenekit.core.filament

import okio.FileSystem
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneBackend
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig

private const val OPENGL_CACHE_SUBDIR = "opengl"

internal actual fun buildSceneBlobCache(
    config: SceneRuntimeConfig,
    logger: SceneLogger,
): SceneBlobCache? {
    if (config.backend is SceneBackend.Vulkan) error("Vulkan is not supported on desktop")
    val directory = when (config.backend) {
        SceneBackend.OpenGl -> config.shaderCacheDir?.div(OPENGL_CACHE_SUBDIR)
        SceneBackend.Metal -> null
        is SceneBackend.Vulkan -> error("Vulkan is not supported on desktop")
    } ?: return null
    return SceneBlobCache(
        fileSystem = FileSystem.SYSTEM,
        directory = directory,
        logger = logger,
    )
}
