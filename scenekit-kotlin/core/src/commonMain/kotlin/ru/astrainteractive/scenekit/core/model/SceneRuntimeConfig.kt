package ru.astrainteractive.scenekit.core.model

public data class SceneRuntimeConfig(
    val concurrentLoads: Int,
    val filamentWorkerThreads: Int,
    val backend: SceneBackend,
) {
    public companion object {
        public const val DEFAULT_CONCURRENT_LOADS: Int = 1
        public const val FILAMENT_DEFAULT_WORKERS: Int = 0
    }
}
