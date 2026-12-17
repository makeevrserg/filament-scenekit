package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFVertexBuffer
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.UIntVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.refTo
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.usePinned
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.geometry.model.MeshStreams
import ru.astrainteractive.scenekit.core.geometry.model.PreparedPart
import ru.astrainteractive.scenekit.core.geometry.model.VertexLayout
import ru.astrainteractive.scenekit.core.util.buildBakedPart
import ru.astrainteractive.scenekit.core.util.buildProceduralPart
import ru.astrainteractive.scenekit.core.util.region
import ru.astrainteractive.scenekit.core.util.toFloatArray
import ru.astrainteractive.scenekit.core.util.toIntArray
import ru.astrainteractive.scenekit.core.util.toPreparedPart
import ru.astrainteractive.scenekit.filamentapple.skf_index_buffer_create
import ru.astrainteractive.scenekit.filamentapple.skf_index_buffer_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_index_buffer_set
import ru.astrainteractive.scenekit.filamentapple.skf_vertex_buffer_create
import ru.astrainteractive.scenekit.filamentapple.skf_vertex_buffer_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_vertex_buffer_set
import sceneapi.v1.DatablockDesc
import sceneapi.v1.IndexType
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.Slice

internal class SceneGeometryStore(
    private val engine: CPointer<SKFEngine>,
    private val folder: SceneFolder,
) {
    private val files = HashMap<String, ByteArray>()
    private val created = ArrayList<GeometryPart>()

    private fun loadFile(uri: String): ByteArray? {
        files[uri]?.let { cached -> return cached }
        val loaded = folder.readOrNull(uri) { readByteArray() } ?: return null
        files[uri] = loaded
        return loaded
    }

    private fun loadSlice(slice: Slice): ByteArray? {
        return loadFile(slice.uri)?.region(slice.offset, slice.length)
    }

    private fun loadFloats(slice: Slice?): FloatArray {
        return slice?.let(::loadSlice)?.toFloatArray() ?: FloatArray(0)
    }

    private fun loadIndices(primitive: PrimitiveDesc, vertexCount: Int): IntArray {
        val bytes = primitive.indices?.let(::loadSlice) ?: return IntArray(vertexCount) { index -> index }
        if (primitive.index_type != IndexType.INDEX_TYPE_U16) return bytes.toIntArray()
        return IntArray(bytes.size / U16_BYTES) { index ->
            val offset = index * U16_BYTES
            val low = bytes[offset].toInt() and BYTE_MASK
            val high = bytes[offset + 1].toInt() and BYTE_MASK
            low or (high shl Byte.SIZE_BITS)
        }
    }

    private fun buildImportedPart(primitive: PrimitiveDesc): PreparedPart? {
        val baked = primitive.baked
        if (baked != null) {
            val blob = loadFile(baked.uri)?.region(baked.offset, baked.length)
            return buildBakedPart(blob, primitive.material)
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
        return streams.toPreparedPart(primitive.material)
    }

    private fun prepareParts(block: DatablockDesc): List<PreparedPart> {
        val procedural = block.procedural
        if (procedural != null) return listOfNotNull(buildProceduralPart(procedural))
        return block.primitives?.primitives.orEmpty().mapNotNull(::buildImportedPart)
    }

    private fun uploadStream(
        vertices: CPointer<SKFVertexBuffer>,
        slot: UInt,
        bytes: ByteArray,
    ) {
        if (bytes.isEmpty()) return
        skf_vertex_buffer_set(
            engine,
            vertices,
            slot,
            bytes.refTo(0),
            bytes.size.toULong(),
        )
    }

    private fun uploadPart(part: PreparedPart): GeometryPart {
        val vertexBuffer = skf_vertex_buffer_create(
            engine,
            part.count.toUInt(),
            false,
        )
        val vertices = checkNotNull(vertexBuffer) {
            "Filament could not allocate a vertex buffer for ${part.count} vertices"
        }
        val indices = checkNotNull(skf_index_buffer_create(engine, part.indices.size.toUInt())) {
            "Filament could not allocate an index buffer for ${part.indices.size} indices"
        }
        uploadStream(
            vertices = vertices,
            slot = VertexLayout.POSITION_SLOT,
            bytes = part.positions,
        )
        if (part.quats.isNotEmpty()) {
            val byteCount = part.quats.size.times(Short.SIZE_BYTES).toULong()
            skf_vertex_buffer_set(
                engine,
                vertices,
                VertexLayout.ORIENTATION_SLOT,
                part.quats.refTo(0),
                byteCount,
            )
        }
        uploadStream(
            vertices = vertices,
            slot = VertexLayout.COLOR_SLOT,
            bytes = part.colors,
        )
        uploadStream(
            vertices = vertices,
            slot = VertexLayout.UV_SLOT,
            bytes = part.uvs,
        )
        part.indices.usePinned { pinned ->
            skf_index_buffer_set(
                engine,
                indices,
                pinned.addressOf(0).reinterpret<UIntVar>(),
                part.indices.size.toULong(),
            )
        }
        return GeometryPart(
            vertices = vertices,
            indices = indices,
            indexCount = part.indices.size,
            box = part.box,
            materialId = part.materialId,
        )
    }

    fun build(block: DatablockDesc): DatablockGeometry? {
        val parts = prepareParts(block).map(::uploadPart)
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

    fun interface Factory {
        operator fun invoke(engine: CPointer<SKFEngine>, folder: SceneFolder): SceneGeometryStore
    }

    private companion object {
        const val U16_BYTES = 2
        const val BYTE_MASK = 0xFF
    }
}
