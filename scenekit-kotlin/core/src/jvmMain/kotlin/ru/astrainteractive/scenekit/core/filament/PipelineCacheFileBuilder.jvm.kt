package ru.astrainteractive.scenekit.core.filament

import okio.FileSystem
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneBackend
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig

private const val VULKAN_CACHE_SUBDIR = "vulkan"
private const val VULKAN_SIBLING_CACHE_DIR = "vk-blob-cache"
private const val OPENGL_CACHE_SUBDIR = "opengl"

internal actual fun buildSceneBlobCache(
    config: SceneRuntimeConfig,
    logger: SceneLogger,
): SceneBlobCache? {
    val directory = when (val backend = config.backend) {
        is SceneBackend.Vulkan -> {
            config.shaderCacheDir?.div(VULKAN_CACHE_SUBDIR)
                ?: backend.pipelineCacheFile.parent?.div(VULKAN_SIBLING_CACHE_DIR)
        }
        SceneBackend.OpenGl -> config.shaderCacheDir?.div(OPENGL_CACHE_SUBDIR)
        SceneBackend.Metal -> null
    } ?: return null
    return SceneBlobCache(
        fileSystem = FileSystem.SYSTEM,
        directory = directory,
        logger = logger,
    )
}
