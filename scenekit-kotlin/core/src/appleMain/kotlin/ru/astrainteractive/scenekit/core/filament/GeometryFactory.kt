package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.UIntVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.usePinned
import kotlinx.cinterop.refTo
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.filamentapple.skf_index_buffer_create
import ru.astrainteractive.scenekit.filamentapple.skf_index_buffer_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_index_buffer_set
import ru.astrainteractive.scenekit.filamentapple.skf_vertex_buffer_create
import ru.astrainteractive.scenekit.filamentapple.skf_vertex_buffer_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_vertex_buffer_set
import sceneapi.v1.DatablockDesc
import sceneapi.v1.IndexType
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.ProceduralDesc
import sceneapi.v1.Slice
import uniffi.sk_ffi.MeshData
import uniffi.sk_ffi.planeMesh
import uniffi.sk_ffi.sphereMesh

internal class GeometryFactory(
    private val engine: CPointer<SKFEngine>,
    private val folder: SceneFolder,
) {
    private val files = HashMap<String, ByteArray>()
    private val created = ArrayList<GeometryPart>()

    fun build(block: DatablockDesc): DatablockGeometry? {
        val parts = prepareParts(block).map(::createPart)
        if (parts.isEmpty()) return null
        created += parts
        return DatablockGeometry(parts = parts, isProcedural = block.procedural != null)
    }

    fun finishPreparing() {
        files.clear()
    }

    fun close() {
        created.forEach { part ->
            skf_vertex_buffer_destroy(engine, part.vertices)
            skf_index_buffer_destroy(engine, part.indices)
        }
        created.clear()
    }

    private fun prepareParts(block: DatablockDesc): List<PreparedPart> {
        val procedural = block.procedural
        if (procedural != null) return listOfNotNull(buildProceduralPart(procedural))
        return block.primitives?.primitives.orEmpty().mapNotNull(::buildImportedPart)
    }

    private fun buildProceduralPart(spec: ProceduralDesc): PreparedPart? {
        val sphere = spec.sphere
        val plane = spec.plane
        val mesh: MeshData = when {
            sphere != null -> {
                val segments = maxOf(sphere.segments, MINIMUM_SPHERE_SEGMENTS)
                sphereMesh(
                    radius = sphere.radius,
                    longitudeSegments = segments.toUInt(),
                    latitudeSegments = maxOf(segments / RINGS_PER_SEGMENT, MINIMUM_SPHERE_RINGS).toUInt(),
                    flipV = false,
                )
            }

            plane != null -> planeMesh(
                width = plane.width,
                depth = plane.depth,
                segmentsX = maxOf(plane.segments_x, 1).toUInt(),
                segmentsY = maxOf(plane.segments_y, 1).toUInt(),
                orientation = plane.orientation,
                flipV = false,
            )

            else -> return null
        }
        val count = mesh.vertexCount.toInt()
        if (count <= 0 || mesh.indices.isEmpty()) return null
        val streams = MeshStreams(
            positions = mesh.positions.toFloatArray(),
            normals = mesh.normals.toFloatArray(),
            uvs = mesh.uvs.toFloatArray(),
            colors = FloatArray(0),
            tangents = FloatArray(0),
            indices = mesh.indices.toIntArray(),
        )
        return PreparedPart(
            count = count,
            positions = mesh.positions,
            quats = streams.computeOrientation(),
            colors = mesh.colors,
            uvs = mesh.uvs,
            indices = streams.indices,
            box = MeshMath.computeBox(mesh.bounds),
            materialId = spec.material,
        )
    }

    private fun buildImportedPart(primitive: PrimitiveDesc): PreparedPart? {
        val baked = primitive.baked
        if (baked != null) {
            val blob = loadFile(baked.uri)?.region(baked.offset, baked.length)
            return BakedMesh.buildPart(blob, primitive.material)
        }
        val positions = primitive.positions?.let(::loadSlice)?.toFloatArray() ?: return null
        val streams = MeshStreams(
            positions = positions,
            normals = loadFloats(primitive.normals),
            uvs = loadFloats(primitive.uvs),
            colors = loadFloats(primitive.colors),
            tangents = loadFloats(primitive.tangents),
            indices = loadIndices(primitive, positions.size / VertexLayout.POSITION_COMPONENTS),
        )
        return MeshMath.buildPart(streams, primitive.material)
    }

    private fun loadIndices(primitive: PrimitiveDesc, vertexCount: Int): IntArray {
        val bytes = primitive.indices?.let(::loadSlice) ?: return IntArray(vertexCount) { index -> index }
        if (primitive.index_type != IndexType.INDEX_TYPE_U16) return bytes.toIntArray()
        return IntArray(bytes.size / U16_BYTES) { index ->
            val offset = index * U16_BYTES
            (bytes[offset].toInt() and BYTE_MASK) or ((bytes[offset + 1].toInt() and BYTE_MASK) shl Byte.SIZE_BITS)
        }
    }

    private fun loadFloats(slice: Slice?): FloatArray {
        return slice?.let(::loadSlice)?.toFloatArray() ?: FloatArray(0)
    }

    private fun loadSlice(slice: Slice): ByteArray? {
        return loadFile(slice.uri)?.region(slice.offset, slice.length)
    }

    private fun loadFile(uri: String): ByteArray? {
        files[uri]?.let { cached -> return cached }
        val loaded = folder.readOrNull(uri) { readByteArray() } ?: return null
        files[uri] = loaded
        return loaded
    }

    private fun createPart(part: PreparedPart): GeometryPart {
        val vertices = checkNotNull(skf_vertex_buffer_create(engine, part.count.toUInt(), false)) {
            "Filament could not allocate a vertex buffer for ${part.count} vertices"
        }
        val indices = checkNotNull(skf_index_buffer_create(engine, part.indices.size.toUInt())) {
            "Filament could not allocate an index buffer for ${part.indices.size} indices"
        }
        uploadStream(vertices, VertexLayout.POSITION_SLOT, part.positions)
        if (part.quats.isNotEmpty()) {
            val byteCount = (part.quats.size * Short.SIZE_BYTES).toULong()
            skf_vertex_buffer_set(engine, vertices, VertexLayout.ORIENTATION_SLOT, part.quats.refTo(0), byteCount)
        }
        uploadStream(vertices, VertexLayout.COLOR_SLOT, part.colors)
        uploadStream(vertices, VertexLayout.UV_SLOT, part.uvs)
        part.indices.usePinned { pinned ->
            skf_index_buffer_set(engine, indices, pinned.addressOf(0).reinterpret<UIntVar>(), part.indices.size.toULong())
        }
        return GeometryPart(
            vertices = vertices,
            indices = indices,
            indexCount = part.indices.size,
            box = part.box,
            materialId = part.materialId,
        )
    }

    private fun uploadStream(
        vertices: CPointer<cnames.structs.SKFVertexBuffer>,
        slot: UInt,
        bytes: ByteArray,
    ) {
        if (bytes.isEmpty()) return
        skf_vertex_buffer_set(engine, vertices, slot, bytes.refTo(0), bytes.size.toULong())
    }

    private companion object {
        const val MINIMUM_SPHERE_SEGMENTS = 3
        const val MINIMUM_SPHERE_RINGS = 2
        const val RINGS_PER_SEGMENT = 2
        const val U16_BYTES = 2
        const val BYTE_MASK = 0xFF
    }
}
