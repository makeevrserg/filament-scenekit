package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneBackend

internal actual fun buildPipelineCacheFile(backend: SceneBackend, logger: SceneLogger): PipelineCacheFile? {
    if (backend is SceneBackend.Vulkan) error("Vulkan is not supported on desktop")
    return null
}
