package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.SceneBackend
import com.google.android.filament.Engine

internal actual fun Engine.Builder.applyPlatformBackend(backend: SceneBackend): Engine.Builder {
    if (backend is SceneBackend.Vulkan) error("Vulkan is not supported on desktop")
    return this
}

internal actual fun formatPipelineCacheStats(): String = "pipelineCache=-"
