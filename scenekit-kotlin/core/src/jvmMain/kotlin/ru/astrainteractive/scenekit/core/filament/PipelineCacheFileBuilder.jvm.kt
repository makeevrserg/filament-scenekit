package ru.astrainteractive.scenekit.core.filament

import okio.FileSystem
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneBackend

internal actual fun buildPipelineCacheFile(backend: SceneBackend, logger: SceneLogger): PipelineCacheFile? {
    if (backend !is SceneBackend.Vulkan) return null
    return PipelineCacheFile(
        fileSystem = FileSystem.SYSTEM,
        path = backend.pipelineCacheFile,
        logger = logger,
    )
}
