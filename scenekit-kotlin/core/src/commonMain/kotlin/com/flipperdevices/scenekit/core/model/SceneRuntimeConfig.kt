package com.flipperdevices.scenekit.core.model

import com.flipperdevices.scenekit.core.util.selectPlatformBackend

public data class SceneRuntimeConfig(
    val concurrentLoads: Int,
    val filamentWorkerThreads: Int,
    val backend: SceneBackend,
) {
    public companion object {
        private const val FILAMENT_DEFAULT_WORKERS = 0

        public val DEFAULT: SceneRuntimeConfig = SceneRuntimeConfig(
            concurrentLoads = 1,
            filamentWorkerThreads = FILAMENT_DEFAULT_WORKERS,
            backend = selectPlatformBackend(),
        )
    }
}
