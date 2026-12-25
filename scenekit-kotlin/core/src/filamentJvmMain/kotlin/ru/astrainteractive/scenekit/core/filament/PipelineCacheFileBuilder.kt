package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneBackend

internal expect fun buildPipelineCacheFile(backend: SceneBackend, logger: SceneLogger): PipelineCacheFile?
