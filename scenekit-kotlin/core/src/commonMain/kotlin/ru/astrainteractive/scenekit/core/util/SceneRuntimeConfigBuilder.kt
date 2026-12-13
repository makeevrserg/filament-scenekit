package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig

public fun buildDefaultSceneRuntimeConfig(): SceneRuntimeConfig {
    return SceneRuntimeConfig(
        concurrentLoads = SceneRuntimeConfig.DEFAULT_CONCURRENT_LOADS,
        filamentWorkerThreads = SceneRuntimeConfig.FILAMENT_DEFAULT_WORKERS,
        backend = selectPlatformBackend(),
    )
}
