package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.Engine
import ru.astrainteractive.scenekit.core.model.SceneBackend

internal fun SceneBackend.toFilamentBackend(): Engine.Backend {
    return when (this) {
        SceneBackend.OpenGl -> Engine.Backend.OPENGL
        SceneBackend.Metal -> Engine.Backend.METAL
        is SceneBackend.Vulkan -> Engine.Backend.VULKAN
    }
}
