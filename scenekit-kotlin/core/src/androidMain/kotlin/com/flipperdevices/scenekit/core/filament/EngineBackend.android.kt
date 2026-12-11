package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.SceneBackend
import com.google.android.filament.Engine

internal actual fun Engine.Builder.applyPlatformBackend(backend: SceneBackend): Engine.Builder {
    if (backend is SceneBackend.Vulkan) pipelineCacheFile(backend.pipelineCacheFile.toString())
    return this
}

internal actual fun formatPipelineCacheStats(): String {
    val stats = Engine.getPipelineCacheFileStats()
    return "pipelineCacheLoadedBytes=${stats.getOrNull(0)} pipelineCacheWritten=${stats.getOrNull(1)} " +
        "pipelineCacheRefused=${stats.getOrNull(2)} pipelineCacheUnsaved=${Engine.isPipelineCacheUnsaved()}"
}
