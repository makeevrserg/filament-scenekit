package com.flipperdevices.scenekit.core.model

public data class SceneRuntimeConfig(
    val renderThreads: Int,
    val concurrentLoads: Int,
    val filamentWorkerThreads: Int,
) {
    public companion object {
        private const val SMALL_DEVICE_CORES = 4
        private const val FILAMENT_DEFAULT_WORKERS = 0

        public fun forDevice(cores: Int, isLowRamDevice: Boolean): SceneRuntimeConfig {
            val isSmallDevice = isLowRamDevice || cores <= SMALL_DEVICE_CORES
            return SceneRuntimeConfig(
                renderThreads = if (isSmallDevice) 1 else 2,
                concurrentLoads = 1,
                filamentWorkerThreads = FILAMENT_DEFAULT_WORKERS,
            )
        }
    }
}
