package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.RenderOptions
import com.flipperdevices.scenekit.core.util.floatRegion
import com.flipperdevices.scenekit.core.util.littleEndianFloats
import com.flipperdevices.scenekit.core.util.littleEndianInts
import com.flipperdevices.scenekit.core.util.readDirectOrNull
import com.flipperdevices.scenekit.core.util.region
import com.flipperdevices.scenekit.core.util.toFloatArray
import com.google.android.filament.Box
import com.google.android.filament.Engine
import com.google.android.filament.IndexBuffer
import com.google.android.filament.SurfaceOrientation
import com.google.android.filament.VertexBuffer
import java.nio.Buffer
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.IntBuffer
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import sceneapi.v1.DatablockDesc
import sceneapi.v1.IndexType
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.ProceduralDesc
import sceneapi.v1.Slice
import uniffi.sk_ffi.planeMesh
import uniffi.sk_ffi.sphereMesh

private const val MIN_SPHERE_SEGMENTS = 3
private const val MIN_SPHERE_RINGS = 2
private const val MIN_HALF_EXTENT = 1e-3f
private const val BYTE_MAX = 255f
private const val BAKED_MAGIC = 0x314D4B53
private const val BAKED_VERSION = 1
private const val BAKED_FLAG_ORIENT_WITH_UVS = 1
private const val BAKED_BOUNDS_AT = 16
private const val BAKED_SECTIONS_AT = 40
private const val BOUNDS_SIZE = 6

private enum class BakedSection { POSITIONS, NORMALS, UVS, TANGENTS, COLORS, INDICES }

internal class PartData(
    private val positionValues: Lazy<FloatArray>,
    private val normalValues: Lazy<FloatArray?>,
    private val uvValues: Lazy<FloatArray?>,
    private val indexValues: Lazy<IntArray>,
) {
    val positions: FloatArray get() = positionValues.value
    val normals: FloatArray? get() = normalValues.value
    val uvs: FloatArray? get() = uvValues.value
    val indices: IntArray get() = indexValues.value
}

private class GpuBuffers(
    val count: Int,
    val positions: Buffer,
    val quats: ByteBuffer,
    val colors: ByteBuffer,
    val uvs: Buffer,
    val indices: IntBuffer,
    val box: Box,
)

private class PreparedPart(val buffers: GpuBuffers, val materialId: String?, val data: PartData)

internal class GeometryPart(val vertices: VertexBuffer, val indices: IndexBuffer, val box: Box, val materialId: String?, val data: PartData)

internal class DatablockGeometry(val parts: List<GeometryPart>, val procedural: Boolean)

internal class GeometryFactory(private val engine: Engine, private val folder: SceneFolder, private val options: RenderOptions) {
    private val files = ConcurrentHashMap<String, ByteArray>()
    private val prepared = HashMap<String, List<PreparedPart>>()
    private val created = mutableListOf<GeometryPart>()

    suspend fun prepare(blocks: List<DatablockDesc>, dispatcher: CoroutineDispatcher) {
        val parts = coroutineScope {
            blocks.map { block -> async(dispatcher) { prepareParts(block) } }.awaitAll()
        }
        blocks.forEachIndexed { index, block -> prepared[block.uid] = parts[index] }
    }

    fun finishPreparing() {
        prepared.clear()
        files.clear()
    }

    fun build(block: DatablockDesc): DatablockGeometry? {
        val parts = (prepared[block.uid] ?: prepareParts(block)).map(::createPart)
        if (parts.isEmpty()) return null
        created += parts
        return DatablockGeometry(parts, block.procedural != null)
    }

    fun reshape(part: GeometryPart, positions: FloatArray, normals: FloatArray?) {
        val count = positions.size / 3
        val data = part.data
        if (count != data.positions.size / 3) return
        val positionBuffer = floatBuffer(positions)
        val normalBuffer = normals?.takeIf { it.size == positions.size }?.let(::floatBuffer)
        val quats = computeOrientation(count, positionBuffer, normalBuffer, data.uvs?.let(::floatBuffer), null, intBuffer(data.indices))
        part.vertices.setBufferAt(engine, 0, positionBuffer)
        part.vertices.setBufferAt(engine, 1, quats)
    }

    fun close() {
        created.forEach {
            engine.destroyVertexBuffer(it.vertices)
            engine.destroyIndexBuffer(it.indices)
        }
        created.clear()
    }

    private fun prepareParts(block: DatablockDesc): List<PreparedPart> {
        val procedural = block.procedural
        if (procedural != null) return listOfNotNull(proceduralPart(procedural))
        return block.primitives?.primitives.orEmpty().mapNotNull(::importedPart)
    }

    private fun proceduralPart(spec: ProceduralDesc): PreparedPart? {
        val sphere = spec.sphere
        val plane = spec.plane
        val mesh = when {
            sphere != null -> {
                val segments = sphere.segments.coerceAtLeast(MIN_SPHERE_SEGMENTS)
                val rings = if (options.sphereFullRings) segments else (segments / 2).coerceAtLeast(MIN_SPHERE_RINGS)
                sphereMesh(sphere.radius, segments.toUInt(), rings.toUInt(), options.flipV)
            }

            plane != null -> planeMesh(
                plane.width,
                plane.depth,
                plane.segments_x.coerceAtLeast(1).toUInt(),
                plane.segments_y.coerceAtLeast(1).toUInt(),
                plane.orientation,
                options.flipV,
            )

            else -> return null
        }
        val count = mesh.vertexCount.toInt()
        if (count == 0 || mesh.indices.isEmpty()) return null
        val positions = buildDirectBuffer(mesh.positions)
        val uvs = buildDirectBuffer(mesh.uvs)
        val indices = buildDirectBuffer(mesh.indices).asIntBuffer()
        val quats = computeOrientation(count, positions.asFloatBuffer(), buildDirectBuffer(mesh.normals).asFloatBuffer(), uvs.asFloatBuffer(), null, indices)
        val buffers = GpuBuffers(count, positions, quats, buildDirectBuffer(mesh.colors), uvs, indices, buildBox(mesh.bounds.toFloatArray()))
        val data = PartData(
            lazy { mesh.positions.littleEndianFloats() },
            lazy { mesh.normals.littleEndianFloats() },
            lazy { mesh.uvs.littleEndianFloats() },
            lazy { mesh.indices.littleEndianInts() },
        )
        return PreparedPart(buffers, spec.material, data)
    }

    private fun importedPart(primitive: PrimitiveDesc): PreparedPart? {
        primitive.baked?.let { baked -> return bakedPart(baked, primitive.material) }
        val positions = primitive.positions?.let(::readFloats) ?: return null
        val indices = primitive.indices?.let { slice -> readIndices(slice, primitive.index_type) } ?: IntArray(positions.size / 3) { it }
        return makePart(
            positions = positions,
            normals = primitive.normals?.let(::readFloats),
            uvs = primitive.uvs?.let(::readFloats),
            colors = primitive.colors?.let(::readFloats),
            tangents = primitive.tangents?.let(::readFloats),
            indices = indices,
            material = primitive.material,
        )
    }

    private fun bakedPart(slice: Slice, material: String?): PreparedPart? {
        val blob = folder.readDirectOrNull(slice.uri)?.region(slice.offset, slice.length)?.order(ByteOrder.LITTLE_ENDIAN)
        if (blob == null || blob.getInt(0) != BAKED_MAGIC || blob.getInt(Int.SIZE_BYTES) != BAKED_VERSION) {
            println("baked mesh unreadable: ${slice.uri}")
            return null
        }
        val count = blob.getInt(2 * Int.SIZE_BYTES)
        val indices = blob.section(BakedSection.INDICES)?.order(ByteOrder.LITTLE_ENDIAN)?.asIntBuffer()
        if (count == 0 || indices == null || !indices.hasRemaining()) return null
        val positions = blob.floatSection(BakedSection.POSITIONS) ?: return null
        val normals = blob.floatSection(BakedSection.NORMALS)
        val uvs = blob.floatSection(BakedSection.UVS) ?: return null
        val orientUvs = uvs.takeIf { blob.getInt(3 * Int.SIZE_BYTES) and BAKED_FLAG_ORIENT_WITH_UVS != 0 }
        val colors = blob.section(BakedSection.COLORS) ?: return null
        val quats = computeOrientation(count, positions, normals, orientUvs, blob.floatSection(BakedSection.TANGENTS), indices)
        val bounds = FloatArray(BOUNDS_SIZE) { axis -> blob.getFloat(BAKED_BOUNDS_AT + axis * Float.SIZE_BYTES) }
        val buffers = GpuBuffers(count, positions, quats, colors, uvs, indices, buildBox(bounds))
        val data = PartData(
            lazy { positions.toFloatArray() },
            lazy { normals?.toFloatArray() },
            lazy { orientUvs?.toFloatArray() },
            lazy { IntArray(indices.remaining()).also { values -> indices.duplicate().get(values) } },
        )
        return PreparedPart(buffers, material, data)
    }

    private fun ByteBuffer.section(section: BakedSection): ByteBuffer? {
        val at = BAKED_SECTIONS_AT + section.ordinal * 2 * Int.SIZE_BYTES
        val length = getInt(at + Int.SIZE_BYTES)
        return if (length == 0) null else region(getInt(at), length)
    }

    private fun ByteBuffer.floatSection(section: BakedSection): FloatBuffer? {
        val at = BAKED_SECTIONS_AT + section.ordinal * 2 * Int.SIZE_BYTES
        val length = getInt(at + Int.SIZE_BYTES)
        return if (length == 0) null else floatRegion(getInt(at), length)
    }

    private fun readFloats(slice: Slice): FloatArray = readBytes(slice).littleEndianFloats()

    private fun readIndices(slice: Slice, type: IndexType): IntArray {
        val bytes = readBytes(slice)
        return when (type) {
            IndexType.INDEX_TYPE_U16 -> {
                val shorts = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer()
                IntArray(shorts.remaining()) { shorts.get(it).toInt() and 0xFFFF }
            }

            IndexType.INDEX_TYPE_U32 -> bytes.littleEndianInts()
        }
    }

    private fun readBytes(slice: Slice): ByteArray {
        val file = files.computeIfAbsent(slice.uri, folder::bytes)
        return file.copyOfRange(slice.offset, slice.offset + slice.length)
    }

    private fun makePart(
        positions: FloatArray,
        normals: FloatArray?,
        uvs: FloatArray?,
        colors: FloatArray?,
        tangents: FloatArray?,
        indices: IntArray,
        material: String?,
    ): PreparedPart? {
        val count = positions.size / 3
        if (count == 0 || indices.isEmpty()) return null
        val positionBuffer = floatBuffer(positions)
        val indexBuffer = intBuffer(indices)
        val quats = computeOrientation(count, positionBuffer, normals?.let(::floatBuffer), uvs?.let(::floatBuffer), tangents?.let(::floatBuffer), indexBuffer)
        val colorBytes = ByteBuffer.allocateDirect(count * 4).order(ByteOrder.nativeOrder())
        for (v in 0 until count) {
            for (c in 0 until 4) {
                val value = if (colors != null && colors.size >= (v + 1) * 4) colors[v * 4 + c] else 1f
                colorBytes.put((value.coerceIn(0f, 1f) * BYTE_MAX + 0.5f).toInt().toByte())
            }
        }
        colorBytes.flip()
        val uvBuffer = floatBuffer(uvs?.takeIf { it.size >= count * 2 } ?: FloatArray(count * 2))
        val buffers = GpuBuffers(count, positionBuffer, quats, colorBytes, uvBuffer, indexBuffer, boundingBox(positions))
        return PreparedPart(buffers, material, PartData(lazyOf(positions), lazyOf(normals), lazyOf(uvs), lazyOf(indices)))
    }

    private fun createPart(part: PreparedPart): GeometryPart {
        val buffers = part.buffers
        val vertices = VertexBuffer.Builder().bufferCount(4).vertexCount(buffers.count)
            .attribute(VertexBuffer.VertexAttribute.POSITION, 0, VertexBuffer.AttributeType.FLOAT3, 0, 0)
            .attribute(VertexBuffer.VertexAttribute.TANGENTS, 1, VertexBuffer.AttributeType.SHORT4, 0, 0)
            .normalized(VertexBuffer.VertexAttribute.TANGENTS)
            .attribute(VertexBuffer.VertexAttribute.COLOR, 2, VertexBuffer.AttributeType.UBYTE4, 0, 0)
            .normalized(VertexBuffer.VertexAttribute.COLOR)
            .attribute(VertexBuffer.VertexAttribute.UV0, 3, VertexBuffer.AttributeType.FLOAT2, 0, 0)
            .build(engine)
        vertices.setBufferAt(engine, 0, buffers.positions)
        vertices.setBufferAt(engine, 1, buffers.quats)
        vertices.setBufferAt(engine, 2, buffers.colors)
        vertices.setBufferAt(engine, 3, buffers.uvs)
        val indexBuffer = IndexBuffer.Builder().indexCount(buffers.indices.remaining()).bufferType(IndexBuffer.Builder.IndexType.UINT).build(engine)
        indexBuffer.setBuffer(engine, buffers.indices)
        return GeometryPart(vertices, indexBuffer, buffers.box, part.materialId, part.data)
    }

    private fun computeOrientation(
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
            normals != null && hasUvs -> builder.normals(normals).uvs(uvs!!).positions(positions).triangleCount(indices.remaining() / 3).triangles_uint32(indices)
            normals != null -> builder.normals(normals)
            else -> builder.positions(positions).triangleCount(indices.remaining() / 3).triangles_uint32(indices)
        }
        val orientation = builder.build()
        val quats = ByteBuffer.allocateDirect(count * 4 * Short.SIZE_BYTES).order(ByteOrder.nativeOrder())
        orientation.getQuatsAsShort(quats.asShortBuffer())
        orientation.destroy()
        return quats
    }

    private fun boundingBox(positions: FloatArray): Box {
        val bounds = floatArrayOf(Float.MAX_VALUE, Float.MAX_VALUE, Float.MAX_VALUE, -Float.MAX_VALUE, -Float.MAX_VALUE, -Float.MAX_VALUE)
        for (i in positions.indices) {
            val axis = i % 3
            bounds[axis] = minOf(bounds[axis], positions[i])
            bounds[axis + 3] = maxOf(bounds[axis + 3], positions[i])
        }
        return buildBox(bounds)
    }

    private fun buildBox(bounds: FloatArray): Box = Box(
        (bounds[0] + bounds[3]) / 2, (bounds[1] + bounds[4]) / 2, (bounds[2] + bounds[5]) / 2,
        maxOf((bounds[3] - bounds[0]) / 2, MIN_HALF_EXTENT), maxOf((bounds[4] - bounds[1]) / 2, MIN_HALF_EXTENT), maxOf((bounds[5] - bounds[2]) / 2, MIN_HALF_EXTENT),
    )

    private fun buildDirectBuffer(bytes: ByteArray): ByteBuffer {
        val buffer = ByteBuffer.allocateDirect(bytes.size).order(ByteOrder.nativeOrder())
        buffer.put(bytes)
        buffer.flip()
        return buffer
    }

    private fun floatBuffer(values: FloatArray): FloatBuffer {
        val buffer = ByteBuffer.allocateDirect(values.size * Float.SIZE_BYTES).order(ByteOrder.nativeOrder()).asFloatBuffer()
        buffer.put(values)
        buffer.flip()
        return buffer
    }

    private fun intBuffer(values: IntArray): IntBuffer {
        val buffer = ByteBuffer.allocateDirect(values.size * Int.SIZE_BYTES).order(ByteOrder.nativeOrder()).asIntBuffer()
        buffer.put(values)
        buffer.flip()
        return buffer
    }
}
