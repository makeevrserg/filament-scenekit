package ru.astrainteractive.scenekit.core.util

import okio.Path
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.model.SceneBackend
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig

private const val DATA_PATH_PROPERTY = "scenekit.filament.data.path"
private const val DEFAULT_DATA_DIRECTORY = ".scenekit-filament"
private const val PIPELINE_CACHE_FILE = "pipeline-cache.bin"

private fun resolvePipelineCacheFile(): Path {
    val dataPath = System.getProperty(DATA_PATH_PROPERTY)?.toPath()
        ?: System.getProperty("user.home").toPath().resolve(DEFAULT_DATA_DIRECTORY)
    return dataPath / PIPELINE_CACHE_FILE
}

internal actual fun selectPlatformBackend(): SceneBackend {
    val isMacOs = System.getProperty("os.name").startsWith("Mac")
    return if (isMacOs) SceneBackend.Metal else SceneBackend.Vulkan(resolvePipelineCacheFile())
}

internal actual fun selectDefaultFilamentWorkers(): Int = SceneRuntimeConfig.FILAMENT_DEFAULT_WORKERS
