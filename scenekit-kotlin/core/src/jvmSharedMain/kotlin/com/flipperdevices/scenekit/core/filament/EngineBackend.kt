package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.model.SceneBackend
import com.google.android.filament.Engine

internal expect fun Engine.Builder.applyPlatformBackend(backend: SceneBackend): Engine.Builder

internal expect fun formatPipelineCacheStats(): String
