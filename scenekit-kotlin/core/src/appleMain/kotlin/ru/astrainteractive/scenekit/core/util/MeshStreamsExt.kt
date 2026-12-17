package ru.astrainteractive.scenekit.core.util

import kotlinx.cinterop.UIntVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.refTo
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.toCValues
import kotlinx.cinterop.usePinned
import ru.astrainteractive.scenekit.core.geometry.model.MeshStreams
import ru.astrainteractive.scenekit.core.geometry.model.PreparedPart
import ru.astrainteractive.scenekit.core.geometry.model.VertexLayout
import ru.astrainteractive.scenekit.filamentapple.skf_orientation

private const val COLOR_SCALE = 255f
private const val COLOR_ROUNDING = 0.5f
private const val OPAQUE_WHITE: Byte = -1

internal fun MeshStreams.computeOrientation(): ShortArray {
    val count = vertexCount
    val quats = ShortArray(count * VertexLayout.ORIENTATION_COMPONENTS)
    if (count == 0 || indices.isEmpty()) return quats
    val usableNormals = normals.takeIf { values -> values.size >= count * VertexLayout.POSITION_COMPONENTS }
    val usableUvs = uvs.takeIf { values -> values.size >= count * VertexLayout.UV_COMPONENTS }
    val usableTangents = tangents.takeIf { values -> values.size >= count * VertexLayout.ORIENTATION_COMPONENTS }
    val triangleCount = indices.size / VertexLayout.TRIANGLE_CORNERS
    indices.usePinned { pinnedIndices ->
        skf_orientation(
            count.toUInt(),
            positions.refTo(0),
            usableNormals?.toCValues(),
            usableUvs?.toCValues(),
            usableTangents?.toCValues(),
            pinnedIndices.addressOf(0).reinterpret<UIntVar>(),
            triangleCount.toULong(),
            quats.refTo(0),
        )
    }
    return quats
}

internal fun MeshStreams.toPreparedPart(material: String?): PreparedPart? {
    val count = vertexCount
    if (count <= 0 || indices.isEmpty()) return null
    val channels = count * VertexLayout.COLOR_COMPONENTS
    val colorBytes = ByteArray(channels) { OPAQUE_WHITE }
    if (colors.size >= channels) {
        for (index in 0 until channels) {
            val clamped = colors[index].coerceIn(0f, 1f)
            val scaled = clamped * COLOR_SCALE + COLOR_ROUNDING
            colorBytes[index] = scaled.toInt().toByte()
        }
    }
    val uvCount = count * VertexLayout.UV_COMPONENTS
    val uvValues = if (uvs.size >= uvCount) uvs else FloatArray(uvCount)
    return PreparedPart(
        count = count,
        positions = positions.toByteArray(),
        quats = computeOrientation(),
        colors = colorBytes,
        uvs = uvValues.toByteArray(),
        indices = indices,
        box = computeBox(computeBoundingBox(positions)),
        materialId = material,
    )
}
