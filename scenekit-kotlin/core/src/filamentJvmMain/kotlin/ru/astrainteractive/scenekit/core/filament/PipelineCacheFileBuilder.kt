package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig

internal expect fun buildSceneBlobCache(
    config: SceneRuntimeConfig,
    logger: SceneLogger,
): SceneBlobCache?
