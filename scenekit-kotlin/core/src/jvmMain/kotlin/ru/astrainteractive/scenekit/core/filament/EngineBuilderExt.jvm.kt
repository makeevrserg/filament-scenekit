package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import ru.astrainteractive.scenekit.core.model.SceneBackend

internal actual fun Engine.Builder.applyPlatformBackend(backend: SceneBackend): Engine.Builder {
    if (backend is SceneBackend.Vulkan) error("Vulkan is not supported on desktop")
    return this
}
