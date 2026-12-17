package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFIndexBuffer
import cnames.structs.SKFVertexBuffer
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.CValue
import kotlinx.cinterop.UIntVar
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.cValue
import kotlinx.cinterop.refTo
import kotlinx.cinterop.toCValues
import kotlinx.cinterop.usePinned
import platform.posix.memcpy
import ru.astrainteractive.scenekit.filamentapple.SKFBox
import ru.astrainteractive.scenekit.filamentapple.skf_orientation
import kotlin.math.max
import kotlin.math.min

internal object VertexLayout {
    const val POSITION_SLOT = 0u
    const val ORIENTATION_SLOT = 1u
    const val COLOR_SLOT = 2u
    const val UV_SLOT = 3u
    const val POSITION_COMPONENTS = 3
    const val ORIENTATION_COMPONENTS = 4
    const val COLOR_COMPONENTS = 4
    const val UV_COMPONENTS = 2
    const val TRIANGLE_CORNERS = 3
    const val BOUNDS_COMPONENTS = 6
}

internal class MeshBox(
    val cx: Float,
    val cy: Float,
    val cz: Float,
    val hx: Float,
    val hy: Float,
    val hz: Float,
) {
    fun toCValue(): CValue<SKFBox> {
        val box = this
        return cValue {
            cx = box.cx
            cy = box.cy
            cz = box.cz
            hx = box.hx
            hy = box.hy
            hz = box.hz
        }
    }
}

internal class GeometryPart(
    val vertices: CPointer<SKFVertexBuffer>,
    val indices: CPointer<SKFIndexBuffer>,
    val indexCount: Int,
    val box: MeshBox,
    val materialId: String?,
)

internal class DatablockGeometry(
    val parts: List<GeometryPart>,
    val isProcedural: Boolean,
)

internal class MeshStreams(
    val positions: FloatArray,
    val normals: FloatArray,
    val uvs: FloatArray,
    val colors: FloatArray,
    val tangents: FloatArray,
    val indices: IntArray,
) {
    val vertexCount: Int get() = positions.size / VertexLayout.POSITION_COMPONENTS

    fun computeOrientation(): ShortArray {
        val count = vertexCount
        val quats = ShortArray(count * VertexLayout.ORIENTATION_COMPONENTS)
        if (count == 0 || indices.isEmpty()) return quats
        val usableNormals = normals.takeIf { values -> values.size >= count * VertexLayout.POSITION_COMPONENTS }
        val usableUvs = uvs.takeIf { values -> values.size >= count * VertexLayout.UV_COMPONENTS }
        val usableTangents = tangents.takeIf { values -> values.size >= count * VertexLayout.ORIENTATION_COMPONENTS }
        indices.usePinned { pinnedIndices ->
            skf_orientation(
                count.toUInt(),
                positions.refTo(0),
                usableNormals?.toCValues(),
                usableUvs?.toCValues(),
                usableTangents?.toCValues(),
                pinnedIndices.addressOf(0).reinterpret<UIntVar>(),
                (indices.size / VertexLayout.TRIANGLE_CORNERS).toULong(),
                quats.refTo(0),
            )
        }
        return quats
    }
}

internal class PreparedPart(
    val count: Int,
    val positions: ByteArray,
    val quats: ShortArray,
    val colors: ByteArray,
    val uvs: ByteArray,
    val indices: IntArray,
    val box: MeshBox,
    val materialId: String?,
)

internal object MeshMath {
    private const val MINIMUM_HALF_EXTENT = 1e-3f
    private const val HALF = 0.5f
    private const val COLOR_SCALE = 255f
    private const val COLOR_ROUNDING = 0.5f
    private const val OPAQUE_WHITE: Byte = -1

    fun computeBox(bounds: List<Float>): MeshBox {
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

    fun computeBoundingBox(positions: FloatArray): List<Float> {
        val lower = FloatArray(VertexLayout.POSITION_COMPONENTS) { Float.MAX_VALUE }
        val upper = FloatArray(VertexLayout.POSITION_COMPONENTS) { -Float.MAX_VALUE }
        positions.forEachIndexed { index, value ->
            val axis = index % VertexLayout.POSITION_COMPONENTS
            lower[axis] = min(lower[axis], value)
            upper[axis] = max(upper[axis], value)
        }
        return lower.toList() + upper.toList()
    }

    fun buildPart(streams: MeshStreams, material: String?): PreparedPart? {
        val count = streams.vertexCount
        if (count <= 0 || streams.indices.isEmpty()) return null
        val channels = count * VertexLayout.COLOR_COMPONENTS
        val colorBytes = ByteArray(channels) { OPAQUE_WHITE }
        if (streams.colors.size >= channels) {
            for (index in 0 until channels) {
                val clamped = streams.colors[index].coerceIn(0f, 1f)
                colorBytes[index] = (clamped * COLOR_SCALE + COLOR_ROUNDING).toInt().toByte()
            }
        }
        val uvCount = count * VertexLayout.UV_COMPONENTS
        val uvValues = if (streams.uvs.size >= uvCount) streams.uvs else FloatArray(uvCount)
        return PreparedPart(
            count = count,
            positions = streams.positions.toByteArray(),
            quats = streams.computeOrientation(),
            colors = colorBytes,
            uvs = uvValues.toByteArray(),
            indices = streams.indices,
            box = computeBox(computeBoundingBox(streams.positions)),
            materialId = material,
        )
    }
}

internal fun ByteArray.toFloatArray(): FloatArray {
    val out = FloatArray(size / Float.SIZE_BYTES)
    if (out.isEmpty()) return out
    out.usePinned { target ->
        usePinned { source -> memcpy(target.addressOf(0), source.addressOf(0), (out.size * Float.SIZE_BYTES).toULong()) }
    }
    return out
}

internal fun ByteArray.toIntArray(): IntArray {
    val out = IntArray(size / Int.SIZE_BYTES)
    if (out.isEmpty()) return out
    out.usePinned { target ->
        usePinned { source -> memcpy(target.addressOf(0), source.addressOf(0), (out.size * Int.SIZE_BYTES).toULong()) }
    }
    return out
}

internal fun FloatArray.toByteArray(): ByteArray {
    val out = ByteArray(size * Float.SIZE_BYTES)
    if (isEmpty()) return out
    out.usePinned { target ->
        usePinned { source -> memcpy(target.addressOf(0), source.addressOf(0), out.size.toULong()) }
    }
    return out
}

internal fun ByteArray.readIntLe(offset: Int): Int {
    return (this[offset].toInt() and BYTE_MASK) or
        ((this[offset + 1].toInt() and BYTE_MASK) shl 8) or
        ((this[offset + 2].toInt() and BYTE_MASK) shl 16) or
        ((this[offset + 3].toInt() and BYTE_MASK) shl 24)
}

internal fun ByteArray.readLongLe(offset: Int): Long {
    val low = readIntLe(offset).toLong() and INT_MASK
    val high = readIntLe(offset + Int.SIZE_BYTES).toLong() and INT_MASK
    return low or (high shl Int.SIZE_BITS)
}

internal fun ByteArray.readFloatLe(offset: Int): Float = Float.fromBits(readIntLe(offset))

internal fun ByteArray.region(offset: Int, length: Int): ByteArray? {
    if (offset < 0 || length < 0 || offset + length > size) return null
    return copyOfRange(offset, offset + length)
}

private const val BYTE_MASK = 0xFF
private const val INT_MASK = 0xFFFF_FFFFL
