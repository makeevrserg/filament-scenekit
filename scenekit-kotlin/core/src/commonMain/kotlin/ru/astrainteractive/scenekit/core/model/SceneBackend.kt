package ru.astrainteractive.scenekit.core.model

import okio.Path

public sealed interface SceneBackend {
    public data object OpenGl : SceneBackend

    public data object Metal : SceneBackend

    public data class Vulkan(val pipelineCacheFile: Path) : SceneBackend
}
