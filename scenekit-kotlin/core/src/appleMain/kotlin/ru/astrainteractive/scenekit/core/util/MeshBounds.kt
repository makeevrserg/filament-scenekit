package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.geometry.model.MeshBox
import ru.astrainteractive.scenekit.core.geometry.model.VertexLayout
import kotlin.math.max
import kotlin.math.min

private const val MINIMUM_HALF_EXTENT = 1e-3f
private const val HALF = 0.5f

internal fun computeBox(bounds: List<Float>): MeshBox {
    val lower = bounds.take(VertexLayout.POSITION_COMPONENTS)
    val upper = bounds.takeLast(VertexLayout.POSITION_COMPONENTS)
    return MeshBox(
        cx = (lower[0] + upper[0]) * HALF,
        cy = (lower[1] + upper[1]) * HALF,
        cz = (lower[2] + upper[2]) * HALF,
        hx = max((upper[0] - lower[0]) * HALF, MINIMUM_HALF_EXTENT),
        hy = max((upper[1] - lower[1]) * HALF, MINIMUM_HALF_EXTENT),
        hz = max((upper[2] - lower[2]) * HALF, MINIMUM_HALF_EXTENT),
    )
}

internal fun computeBoundingBox(positions: FloatArray): List<Float> {
    val lower = FloatArray(VertexLayout.POSITION_COMPONENTS) { Float.MAX_VALUE }
    val upper = FloatArray(VertexLayout.POSITION_COMPONENTS) { -Float.MAX_VALUE }
    positions.forEachIndexed { index, value ->
        val axis = index % VertexLayout.POSITION_COMPONENTS
        lower[axis] = min(lower[axis], value)
        upper[axis] = max(upper[axis], value)
    }
    return lower.toList() + upper.toList()
}
