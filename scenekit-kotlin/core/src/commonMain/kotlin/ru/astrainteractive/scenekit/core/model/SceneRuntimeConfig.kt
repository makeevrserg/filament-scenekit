package ru.astrainteractive.scenekit.core.model

import okio.Path

public data class SceneRuntimeConfig(
    val concurrentLoads: Int,
    val filamentWorkerThreads: Int,
    val backend: SceneBackend,
    val shaderCacheDir: Path?,
) {
    public constructor(
        concurrentLoads: Int,
        filamentWorkerThreads: Int,
        backend: SceneBackend,
    ) : this(
        concurrentLoads = concurrentLoads,
        filamentWorkerThreads = filamentWorkerThreads,
        backend = backend,
        shaderCacheDir = null,
    )

    public companion object {
        public const val DEFAULT_CONCURRENT_LOADS: Int = 1
        public const val FILAMENT_DEFAULT_WORKERS: Int = 0
    }
}
