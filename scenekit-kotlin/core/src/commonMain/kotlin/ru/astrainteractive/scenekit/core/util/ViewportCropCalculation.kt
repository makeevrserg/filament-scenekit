package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.CenteredViewportRect

private fun alignDimensionToSurfaceParity(surfaceDimension: Int, cropDimension: Int): Int {
    if (cropDimension !in 1 until surfaceDimension) return surfaceDimension
    val parityAdjustment = (surfaceDimension - cropDimension) and 1
    return (cropDimension + parityAdjustment).coerceAtMost(surfaceDimension)
}

internal fun computeCenteredViewport(
    surfaceWidth: Int,
    surfaceHeight: Int,
    cropWidth: Int,
    cropHeight: Int,
): CenteredViewportRect {
    val safeWidth = surfaceWidth.coerceAtLeast(0)
    val safeHeight = surfaceHeight.coerceAtLeast(0)
    val width = alignDimensionToSurfaceParity(safeWidth, cropWidth)
    val height = alignDimensionToSurfaceParity(safeHeight, cropHeight)
    return CenteredViewportRect(
        left = (safeWidth - width) / 2,
        bottom = (safeHeight - height) / 2,
        width = width,
        height = height,
    )
}
