package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine

internal actual fun formatPipelineCacheStats(): String {
    val stats = Engine.getPipelineCacheFileStats()
    return "pipelineCacheLoadedBytes=${stats.getOrNull(0)} pipelineCacheWritten=${stats.getOrNull(1)} " +
        "pipelineCacheRefused=${stats.getOrNull(2)} pipelineCacheUnsaved=${Engine.isPipelineCacheUnsaved()}"
}
