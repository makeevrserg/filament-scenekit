package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.ManifestDatablock
import com.flipperdevices.scenekit.core.manifest.ManifestPrimitive
import com.flipperdevices.scenekit.core.manifest.RenderOptions
import com.flipperdevices.scenekit.core.util.asDouble
import com.flipperdevices.scenekit.core.util.asFloats
import com.flipperdevices.scenekit.core.util.asObject
import com.flipperdevices.scenekit.core.util.asText
import com.flipperdevices.scenekit.core.util.float
import com.flipperdevices.scenekit.core.util.littleEndianFloats
import com.flipperdevices.scenekit.core.util.littleEndianInts
import com.google.android.filament.Box
import com.google.android.filament.Engine
import com.google.android.filament.IndexBuffer
import com.google.android.filament.SurfaceOrientation
import com.google.android.filament.VertexBuffer
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.IntBuffer
import kotlinx.serialization.json.JsonObject
import uniffi.sk_ffi.planeMesh
import uniffi.sk_ffi.sphereMesh

private const val MIN_SPHERE_SEGMENTS = 3
private const val MIN_SPHERE_RINGS = 2
private const val MIN_HALF_EXTENT = 1e-3f
private const val BYTE_MAX = 255f

internal class PartData(val positions: FloatArray, val normals: FloatArray?, val uvs: FloatArray?, val tangents: FloatArray?, val indices: IntArray)

internal class GeometryPart(val vertices: VertexBuffer, val indices: IndexBuffer, val box: Box, val materialId: String?, val data: PartData)

internal class DatablockGeometry(val parts: List<GeometryPart>, val procedural: Boolean)

internal class GeometryFactory(private val engine: Engine, private val folder: SceneFolder, private val options: RenderOptions) {
    private val files = HashMap<String, ByteArray>()
    private val created = mutableListOf<GeometryPart>()

    fun build(block: ManifestDatablock): DatablockGeometry? {
        val procedural = block.procedural
        val parts = if (procedural != null) listOfNotNull(proceduralPart(block, procedural)) else block.primitives.mapNotNull(::importedPart)
        if (parts.isEmpty()) return null
        created += parts
        return DatablockGeometry(parts, procedural != null)
    }

    fun reshape(part: GeometryPart, positions: FloatArray, normals: FloatArray?) {
        val count = positions.size / 3
        val data = part.data
        if (count != data.positions.size / 3) return
        val quats = ByteBuffer.allocateDirect(count * 4 * Short.SIZE_BYTES).order(ByteOrder.nativeOrder())
        orientation(count, positions, normals?.takeIf { it.size == positions.size }, data.uvs, null, data.indices, quats)
        part.vertices.setBufferAt(engine, 0, floatBuffer(positions))
        part.vertices.setBufferAt(engine, 1, quats)
    }

    fun close() {
        created.forEach {
            engine.destroyVertexBuffer(it.vertices)
            engine.destroyIndexBuffer(it.indices)
        }
        created.clear()
    }

    private fun proceduralPart(block: ManifestDatablock, spec: JsonObject): GeometryPart? {
        val mesh = when (spec["type"].asText()) {
            "sphere" -> {
                val segments = spec.float("segments", 16f).toInt().coerceAtLeast(MIN_SPHERE_SEGMENTS)
                val rings = if (options.sphereFullRings) segments else (segments / 2).coerceAtLeast(MIN_SPHERE_RINGS)
                sphereMesh(spec.float("radius", 0.5f), segments.toUInt(), rings.toUInt())
            }

            "plane" -> {
                val size = spec["size"].asFloats() ?: floatArrayOf(1f, 1f)
                val segments = spec["segments"].asFloats() ?: floatArrayOf(1f, 1f)
                planeMesh(
                    size.getOrElse(0) { 1f },
                    size.getOrElse(1) { 1f },
                    segments.getOrElse(0) { 1f }.toInt().coerceAtLeast(1).toUInt(),
                    segments.getOrElse(1) { 1f }.toInt().coerceAtLeast(1).toUInt(),
                    spec["orientation"].asText() ?: "posY",
                )
            }

            else -> return null
        }
        val uvs = mesh.uvs.littleEndianFloats()
        if (options.flipV) for (i in 1 until uvs.size step 2) uvs[i] = 1f - uvs[i]
        return makePart(
            positions = mesh.positions.littleEndianFloats(),
            normals = mesh.normals.littleEndianFloats(),
            uvs = uvs,
            colors = null,
            tangents = null,
            indices = mesh.indices.littleEndianInts(),
            material = block.primitives.firstOrNull()?.material,
        )
    }

    private fun importedPart(primitive: ManifestPrimitive): GeometryPart? {
        val positions = attribute(primitive, "position") ?: return null
        val indices = primitive.indices?.let(::indexData) ?: IntArray(positions.size / 3) { it }
        return makePart(
            positions = positions,
            normals = attribute(primitive, "normal"),
            uvs = attribute(primitive, "texCoord"),
            colors = attribute(primitive, "color"),
            tangents = attribute(primitive, "tangent"),
            indices = indices,
            material = primitive.material,
        )
    }

    private fun attribute(primitive: ManifestPrimitive, kind: String): FloatArray? {
        val accessor = primitive.attributes.firstOrNull { a ->
            val semantic = a["semantic"].asObject()
            semantic?.get("kind").asText() == kind && (semantic?.get("set").asDouble() ?: 0.0) == 0.0
        } ?: return null
        return slice(accessor)?.littleEndianFloats()
    }

    private fun indexData(accessor: JsonObject): IntArray? {
        val bytes = slice(accessor) ?: return null
        return when (accessor["componentType"].asText()) {
            "u16" -> {
                val shorts = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer()
                IntArray(shorts.remaining()) { shorts.get(it).toInt() and 0xFFFF }
            }

            else -> bytes.littleEndianInts()
        }
    }

    private fun slice(accessor: JsonObject): ByteArray? {
        val data = accessor["data"].asObject() ?: return null
        val uri = data["uri"].asText() ?: return null
        val offset = data["byteOffset"].asDouble()?.toInt() ?: 0
        val length = data["byteLength"].asDouble()?.toInt() ?: return null
        val file = files.getOrPut(uri) { folder.bytes(uri) }
        return file.copyOfRange(offset, offset + length)
    }

    private fun makePart(
        positions: FloatArray,
        normals: FloatArray?,
        uvs: FloatArray?,
        colors: FloatArray?,
        tangents: FloatArray?,
        indices: IntArray,
        material: String?,
    ): GeometryPart? {
        val count = positions.size / 3
        if (count == 0 || indices.isEmpty()) return null
        val quats = ByteBuffer.allocateDirect(count * 4 * Short.SIZE_BYTES).order(ByteOrder.nativeOrder())
        orientation(count, positions, normals, uvs, tangents, indices, quats)
        val colorBytes = ByteBuffer.allocateDirect(count * 4).order(ByteOrder.nativeOrder())
        for (v in 0 until count) {
            for (c in 0 until 4) {
                val value = if (colors != null && colors.size >= (v + 1) * 4) colors[v * 4 + c] else 1f
                colorBytes.put((value.coerceIn(0f, 1f) * BYTE_MAX + 0.5f).toInt().toByte())
            }
        }
        colorBytes.flip()
        val uvFloats = uvs?.takeIf { it.size >= count * 2 } ?: FloatArray(count * 2)
        val vertices = VertexBuffer.Builder().bufferCount(4).vertexCount(count)
            .attribute(VertexBuffer.VertexAttribute.POSITION, 0, VertexBuffer.AttributeType.FLOAT3, 0, 0)
            .attribute(VertexBuffer.VertexAttribute.TANGENTS, 1, VertexBuffer.AttributeType.SHORT4, 0, 0)
            .normalized(VertexBuffer.VertexAttribute.TANGENTS)
            .attribute(VertexBuffer.VertexAttribute.COLOR, 2, VertexBuffer.AttributeType.UBYTE4, 0, 0)
            .normalized(VertexBuffer.VertexAttribute.COLOR)
            .attribute(VertexBuffer.VertexAttribute.UV0, 3, VertexBuffer.AttributeType.FLOAT2, 0, 0)
            .build(engine)
        vertices.setBufferAt(engine, 0, floatBuffer(positions))
        vertices.setBufferAt(engine, 1, quats)
        vertices.setBufferAt(engine, 2, colorBytes)
        vertices.setBufferAt(engine, 3, floatBuffer(uvFloats))
        val indexBuffer = IndexBuffer.Builder().indexCount(indices.size).bufferType(IndexBuffer.Builder.IndexType.UINT).build(engine)
        indexBuffer.setBuffer(engine, intBuffer(indices))
        return GeometryPart(vertices, indexBuffer, boundingBox(positions), material, PartData(positions, normals, uvs, tangents, indices))
    }

    private fun orientation(
        count: Int,
        positions: FloatArray,
        normals: FloatArray?,
        uvs: FloatArray?,
        tangents: FloatArray?,
        indices: IntArray,
        out: ByteBuffer,
    ) {
        val builder = SurfaceOrientation.Builder().vertexCount(count)
        val hasUvs = uvs != null && uvs.size >= count * 2
        when {
            normals != null && tangents != null -> builder.normals(floatBuffer(normals)).tangents(floatBuffer(tangents))
            normals != null && hasUvs -> builder.normals(floatBuffer(normals)).uvs(floatBuffer(uvs!!)).positions(floatBuffer(positions))
                .triangleCount(indices.size / 3).triangles_uint32(intBuffer(indices))

            normals != null -> builder.normals(floatBuffer(normals))
            else -> builder.positions(floatBuffer(positions)).triangleCount(indices.size / 3).triangles_uint32(intBuffer(indices))
        }
        val orientation = builder.build()
        orientation.getQuatsAsShort(out.asShortBuffer())
        orientation.destroy()
    }

    private fun boundingBox(positions: FloatArray): Box {
        val min = floatArrayOf(Float.MAX_VALUE, Float.MAX_VALUE, Float.MAX_VALUE)
        val max = floatArrayOf(-Float.MAX_VALUE, -Float.MAX_VALUE, -Float.MAX_VALUE)
        for (i in positions.indices) {
            val axis = i % 3
            min[axis] = minOf(min[axis], positions[i])
            max[axis] = maxOf(max[axis], positions[i])
        }
        return Box(
            (min[0] + max[0]) / 2, (min[1] + max[1]) / 2, (min[2] + max[2]) / 2,
            maxOf((max[0] - min[0]) / 2, MIN_HALF_EXTENT), maxOf((max[1] - min[1]) / 2, MIN_HALF_EXTENT), maxOf((max[2] - min[2]) / 2, MIN_HALF_EXTENT),
        )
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
