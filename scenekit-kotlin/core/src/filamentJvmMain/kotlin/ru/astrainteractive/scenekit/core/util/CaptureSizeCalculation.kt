package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.geometry.model.CaptureSize
import kotlin.math.sqrt

internal fun computeCaptureSize(
    width: Int,
    height: Int,
    maxPixels: Int,
): CaptureSize {
    val pixels = width.toLong() * height
    if (pixels <= maxPixels) return CaptureSize(width, height)
    val scale = sqrt(maxPixels.toDouble() / pixels)
    return CaptureSize(
        width = width.times(scale).toInt().coerceAtLeast(1),
        height = height.times(scale).toInt().coerceAtLeast(1),
    )
}
