package ru.astrainteractive.scenekit.core.util

import com.google.android.filament.Box
import com.google.android.filament.SurfaceOrientation
import ru.astrainteractive.scenekit.core.geometry.model.BakedSection
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.IntBuffer

private const val MIN_HALF_EXTENT = 1e-3f
private const val BAKED_SECTIONS_AT = 40
private const val BYTE_MAX = 255f

internal fun buildVertexColors(count: Int, colors: FloatArray?): ByteBuffer {
    val colorBytes = ByteBuffer.allocateDirect(count * 4).order(ByteOrder.nativeOrder())
    for (vertex in 0 until count) {
        for (channel in 0 until 4) {
            val hasColor = colors != null && colors.size >= (vertex + 1) * 4
            val value = if (hasColor) colors[vertex * 4 + channel] else 1f
            val scaled = value.coerceIn(0f, 1f) * BYTE_MAX + 0.5f
            colorBytes.put(scaled.toInt().toByte())
        }
    }
    colorBytes.flip()
    return colorBytes
}

internal fun buildFilamentBox(bounds: FloatArray): Box {
    return Box(
        (bounds[0] + bounds[3]) / 2,
        (bounds[1] + bounds[4]) / 2,
        (bounds[2] + bounds[5]) / 2,
        maxOf((bounds[3] - bounds[0]) / 2, MIN_HALF_EXTENT),
        maxOf((bounds[4] - bounds[1]) / 2, MIN_HALF_EXTENT),
        maxOf((bounds[5] - bounds[2]) / 2, MIN_HALF_EXTENT),
    )
}

internal fun computeBoundingBox(positions: FloatArray): Box {
    val bounds = floatArrayOf(
        Float.MAX_VALUE,
        Float.MAX_VALUE,
        Float.MAX_VALUE,
        -Float.MAX_VALUE,
        -Float.MAX_VALUE,
        -Float.MAX_VALUE,
    )
    for (index in positions.indices) {
        val axis = index % 3
        bounds[axis] = minOf(bounds[axis], positions[index])
        bounds[axis + 3] = maxOf(bounds[axis + 3], positions[index])
    }
    return buildFilamentBox(bounds)
}

internal fun computeFloatBufferBounds(positions: FloatBuffer): Box {
    val min = floatArrayOf(
        Float.MAX_VALUE,
        Float.MAX_VALUE,
        Float.MAX_VALUE,
    )
    val max = floatArrayOf(
        -Float.MAX_VALUE,
        -Float.MAX_VALUE,
        -Float.MAX_VALUE,
    )
    for (index in 0 until positions.limit()) {
        val axis = index % 3
        val value = positions.get(index)
        min[axis] = minOf(min[axis], value)
        max[axis] = maxOf(max[axis], value)
    }
    return Box(
        (min[0] + max[0]) / 2,
        (min[1] + max[1]) / 2,
        (min[2] + max[2]) / 2,
        (max[0] - min[0]) / 2,
        (max[1] - min[1]) / 2,
        (max[2] - min[2]) / 2,
    )
}

internal fun computeSurfaceOrientation(
    count: Int,
    positions: FloatBuffer,
    normals: FloatBuffer?,
    uvs: FloatBuffer?,
    tangents: FloatBuffer?,
    indices: IntBuffer,
): ByteBuffer {
    val builder = SurfaceOrientation.Builder().vertexCount(count)
    val hasUvs = uvs != null && uvs.remaining() >= count * 2
    when {
        normals != null && tangents != null -> builder.normals(normals).tangents(tangents)
        normals != null && hasUvs -> {
            builder
                .normals(normals)
                .uvs(uvs)
                .positions(positions)
                .triangleCount(indices.remaining() / 3)
                .triangles_uint32(indices)
        }
        normals != null -> builder.normals(normals)
        else -> {
            builder
                .positions(positions)
                .triangleCount(indices.remaining() / 3)
                .triangles_uint32(indices)
        }
    }
    val orientation = builder.build()
    val quats = ByteBuffer.allocateDirect(count * 4 * Short.SIZE_BYTES).order(ByteOrder.nativeOrder())
    orientation.getQuatsAsShort(quats.asShortBuffer())
    orientation.destroy()
    return quats
}

internal fun readBakedSection(blob: ByteBuffer, section: BakedSection): ByteBuffer? {
    val at = BAKED_SECTIONS_AT + section.ordinal * 2 * Int.SIZE_BYTES
    val length = blob.getInt(at + Int.SIZE_BYTES)
    return if (length == 0) null else blob.sliceRegion(blob.getInt(at), length)
}

internal fun readBakedFloatSection(blob: ByteBuffer, section: BakedSection): FloatBuffer? {
    val at = BAKED_SECTIONS_AT + section.ordinal * 2 * Int.SIZE_BYTES
    val length = blob.getInt(at + Int.SIZE_BYTES)
    return if (length == 0) null else blob.sliceFloatRegion(blob.getInt(at), length)
}
