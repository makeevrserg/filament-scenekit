package ru.astrainteractive.scenekit.tools.firstframe.model

import okio.Path

internal data class FirstFrameRequest(
    val scenePath: Path,
    val imagePath: Path,
    val imageFormat: ImageFormat,
    val imageSize: ImageSize,
    val rawBindings: Map<String, String>
)
