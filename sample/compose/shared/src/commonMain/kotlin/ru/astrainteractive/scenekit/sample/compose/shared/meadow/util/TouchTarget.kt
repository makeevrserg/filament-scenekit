package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowFrame
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import kotlin.math.absoluteValue

private const val MIN_HIT_EXTENT_DP = 24f
private const val CLOUD_HIT_MARGIN_DP = 12f
private const val SHEEP_HALF_LENGTH = 0.68f
private const val SHEEP_HALF_HEIGHT = 0.42f

internal const val CLOUD_HALF_WIDTH = 1.25f
internal const val CLOUD_HALF_HEIGHT = 1.08f

private fun Offset.computeHitDistance(extent: Size, squareExtent: Float): Float {
    val isInEllipse = Offset(x / extent.width, y / extent.height).getDistanceSquared() <= 1f
    val isInSquare = x.absoluteValue <= squareExtent && y.absoluteValue <= squareExtent
    return if (isInEllipse || isInSquare) getDistance() else Float.POSITIVE_INFINITY
}

private fun findNearestSlot(distances: Map<Int, Float>): Int? {
    return distances
        .filterValues(Float::isFinite)
        .minByOrNull { entry -> entry.value }
        ?.key
}

internal fun findTouchedCloud(state: MeadowState, frame: MeadowFrame, pointer: Offset): Int? {
    val margin = CLOUD_HIT_MARGIN_DP * frame.density
    val distances = state.clouds
        .indices
        .filter { slot -> state.clouds[slot].isTouchable() }
        .associateWith { slot ->
            val cloud = state.clouds[slot]
            val projection = projectPoint(frame, cloud.position)
            val radius = cloud.computeSize() * projection.pixelsPerMeter
            pointer.minus(projection.center).computeHitDistance(
                extent = Size(CLOUD_HALF_WIDTH * radius + margin, CLOUD_HALF_HEIGHT * radius + margin),
                squareExtent = MIN_HIT_EXTENT_DP * frame.density
            )
        }
    return findNearestSlot(distances)
}

internal fun findTouchedSheep(state: MeadowState, frame: MeadowFrame, pointer: Offset): Int? {
    val minExtent = MIN_HIT_EXTENT_DP * frame.density
    val distances = state.sheep
        .indices
        .filter { slot -> state.sheep[slot].isTouchable() }
        .associateWith { slot ->
            val sheep = state.sheep[slot]
            val projection = projectPoint(frame, sheep.computeBodyCenter())
            val radius = sheep.size * projection.pixelsPerMeter
            pointer.minus(projection.center).computeHitDistance(
                extent = Size(
                    width = SHEEP_HALF_LENGTH.times(radius).coerceAtLeast(minExtent),
                    height = SHEEP_HALF_HEIGHT.times(radius).coerceAtLeast(minExtent)
                ),
                squareExtent = 0f
            )
        }
    return findNearestSlot(distances)
}
