package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.IndexBuffer
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.folder.okio.readDirectOrNull
import ru.astrainteractive.scenekit.core.geometry.model.BakedSection
import ru.astrainteractive.scenekit.core.geometry.model.PartData
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.util.buildFilamentBox
import ru.astrainteractive.scenekit.core.util.buildVertexColors
import ru.astrainteractive.scenekit.core.util.computeBoundingBox
import ru.astrainteractive.scenekit.core.util.computeSurfaceOrientation
import ru.astrainteractive.scenekit.core.util.readBakedFloatSection
import ru.astrainteractive.scenekit.core.util.readBakedSection
import ru.astrainteractive.scenekit.core.util.sliceRegion
import ru.astrainteractive.scenekit.core.util.toDirectFloatBuffer
import ru.astrainteractive.scenekit.core.util.toDirectIntBuffer
import ru.astrainteractive.scenekit.core.util.toFloatArray
import ru.astrainteractive.scenekit.core.util.toLittleEndianFloatArray
import ru.astrainteractive.scenekit.core.util.toLittleEndianIntArray
import sceneapi.v1.DatablockDesc
import sceneapi.v1.IndexType
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.Slice
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executor

internal class SceneGeometryStore(
    private val engine: Engine,
    private val folder: SceneFolder,
    private val options: RenderOptions,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val files = ConcurrentHashMap<String, ByteArray>()
    private val bakedFiles = ConcurrentHashMap<String, ByteBuffer>()
    private val prepared = HashMap<String, List<PreparedPart>>()
    private val created = mutableListOf<GeometryPart>()
    private val uploadPool = ConcurrentHashMap<Int, ConcurrentLinkedQueue<ByteBuffer>>()
    private val runInline = Executor(Runnable::run)

    private fun computeBucketCapacity(bytes: Int): Int {
        val target = bytes.coerceAtLeast(MIN_POOL_BYTES)
        val highest = Integer.highestOneBit(target)
        return if (highest == target) target else highest shl 1
    }

    private fun copyToPooledBuffer(source: ByteBuffer): ByteBuffer {
        val capacity = computeBucketCapacity(source.remaining())
        val queue = uploadPool.computeIfAbsent(capacity) { ConcurrentLinkedQueue() }
        val buffer = queue.poll() ?: ByteBuffer.allocateDirect(capacity).order(ByteOrder.nativeOrder())
        buffer.clear()
        buffer.put(source.duplicate())
        buffer.flip()
        return buffer
    }

    private fun releaseUploadBuffer(buffer: ByteBuffer) {
        val queue = uploadPool[buffer.capacity()] ?: return
        if (queue.size < MAX_POOL_PER_BUCKET) queue.offer(buffer)
    }

    private fun readSliceBytes(slice: Slice): ByteArray {
        val file = files.computeIfAbsent(slice.uri, folder::readBytes)
        return file.copyOfRange(slice.offset, slice.offset + slice.length)
    }

    private fun readSliceFloats(slice: Slice): FloatArray = readSliceBytes(slice).toLittleEndianFloatArray()

    private fun buildBakedPart(slice: Slice, material: String?): PreparedPart? {
        val raw = bakedFiles[slice.uri] ?: folder.readDirectOrNull(slice.uri)?.also { loaded ->
            bakedFiles.putIfAbsent(slice.uri, loaded)
        }
        val blob = raw
            ?.sliceRegion(slice.offset, slice.length)
            ?.order(ByteOrder.LITTLE_ENDIAN)
        if (blob == null) {
            logger.warn(LOG_TAG, "baked mesh unreadable: ${slice.uri}")
            return null
        }
        val hasMagic = blob.getInt(0) == BAKED_MAGIC
        val hasVersion = hasMagic && blob.getInt(Int.SIZE_BYTES) == BAKED_VERSION
        if (!hasVersion) {
            logger.warn(LOG_TAG, "baked mesh unreadable: ${slice.uri}")
            return null
        }
        val count = blob.getInt(2 * Int.SIZE_BYTES)
        val indices = readBakedSection(blob, BakedSection.INDICES)
            ?.order(ByteOrder.LITTLE_ENDIAN)
            ?.asIntBuffer()
        if (count == 0 || indices == null || !indices.hasRemaining()) return null
        val positions = readBakedFloatSection(blob, BakedSection.POSITIONS) ?: return null
        val normals = readBakedFloatSection(blob, BakedSection.NORMALS)
        val uvs = readBakedFloatSection(blob, BakedSection.UVS) ?: return null
        val flags = blob.getInt(3 * Int.SIZE_BYTES)
        val isOrientWithUvs = flags and BAKED_FLAG_ORIENT_WITH_UVS != 0
        val hasBakedQuats = flags and BAKED_FLAG_HAS_QUATS != 0
        val orientUvs = uvs.takeIf { isOrientWithUvs }
        val colors = readBakedSection(blob, BakedSection.COLORS) ?: return null
        val quatsBytes = count * QUAT_BYTES
        val quats = if (hasBakedQuats && blob.capacity() >= quatsBytes) {
            blob.sliceRegion(blob.capacity() - quatsBytes, quatsBytes).order(ByteOrder.nativeOrder())
        } else {
            computeSurfaceOrientation(
                count = count,
                positions = positions,
                normals = normals,
                uvs = orientUvs,
                tangents = readBakedFloatSection(blob, BakedSection.TANGENTS),
                indices = indices,
            )
        }
        val bounds = FloatArray(BOUNDS_SIZE) { axis -> blob.getFloat(BAKED_BOUNDS_AT + axis * Float.SIZE_BYTES) }
        val buffers = GpuBuffers(
            count = count,
            positions = positions,
            quats = quats,
            colors = colors,
            uvs = uvs,
            indices = indices,
            box = buildFilamentBox(bounds),
        )
        val data = PartData(
            positionValues = lazy(positions::toFloatArray),
            normalValues = lazy { normals?.toFloatArray() },
            uvValues = lazy { orientUvs?.toFloatArray() },
            indexValues = lazy {
                val values = IntArray(indices.remaining())
                indices.duplicate().get(values)
                values
            },
        )
        return PreparedPart(
            buffers = buffers,
            materialId = material,
            data = data,
        )
    }

    private fun buildImportedPart(primitive: PrimitiveDesc): PreparedPart? {
        primitive.baked?.let { baked -> return buildBakedPart(baked, primitive.material) }
        val positions = primitive.positions?.let(::readSliceFloats) ?: return null
        val count = positions.size / 3
        val indices = primitive.indices?.let { slice ->
            val bytes = readSliceBytes(slice)
            when (primitive.index_type) {
                IndexType.INDEX_TYPE_U16 -> {
                    val shorts = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer()
                    IntArray(shorts.remaining()) { index -> shorts.get(index).toInt() and 0xFFFF }
                }
                IndexType.INDEX_TYPE_U32 -> bytes.toLittleEndianIntArray()
            }
        } ?: IntArray(count) { index -> index }
        if (count == 0 || indices.isEmpty()) return null

        val normals = primitive.normals?.let(::readSliceFloats)
        val uvs = primitive.uvs?.let(::readSliceFloats)
        val colors = primitive.colors?.let(::readSliceFloats)
        val tangents = primitive.tangents?.let(::readSliceFloats)
        val positionBuffer = positions.toDirectFloatBuffer()
        val indexBuffer = indices.toDirectIntBuffer()
        val quats = computeSurfaceOrientation(
            count = count,
            positions = positionBuffer,
            normals = normals?.toDirectFloatBuffer(),
            uvs = uvs?.toDirectFloatBuffer(),
            tangents = tangents?.toDirectFloatBuffer(),
            indices = indexBuffer,
        )
        val uvValues = uvs?.takeIf { array -> array.size >= count * 2 } ?: FloatArray(count * 2)
        val buffers = GpuBuffers(
            count = count,
            positions = positionBuffer,
            quats = quats,
            colors = buildVertexColors(count, colors),
            uvs = uvValues.toDirectFloatBuffer(),
            indices = indexBuffer,
            box = computeBoundingBox(positions),
        )
        val data = PartData(
            positionValues = lazyOf(positions),
            normalValues = lazyOf(normals),
            uvValues = lazyOf(uvs),
            indexValues = lazyOf(indices),
        )
        return PreparedPart(
            buffers = buffers,
            materialId = primitive.material,
            data = data,
        )
    }

    private fun prepareParts(block: DatablockDesc): List<PreparedPart> {
        val procedural = block.procedural
        if (procedural != null) return listOfNotNull(buildProceduralPart(procedural, options))
        return block.primitives?.primitives.orEmpty().mapNotNull(::buildImportedPart)
    }

    private fun uploadPart(part: PreparedPart): GeometryPart {
        val buffers = part.buffers
        val vertices = buildMeshVertexBuffer(
            engine = engine,
            vertexCount = buffers.count,
            includeFlowAttribute = false,
        )
        uploadMeshVertexBuffers(
            engine = engine,
            vertices = vertices,
            positions = buffers.positions,
            quats = buffers.quats,
            colors = buffers.colors,
            uvs = buffers.uvs,
        )
        val indexBuffer = IndexBuffer.Builder()
            .indexCount(buffers.indices.remaining())
            .bufferType(IndexBuffer.Builder.IndexType.UINT)
            .build(engine)
        indexBuffer.setBuffer(engine, buffers.indices)
        return GeometryPart(
            vertices = vertices,
            indices = indexBuffer,
            box = buffers.box,
            materialId = part.materialId,
            data = part.data,
        )
    }

    suspend fun prepare(blocks: List<DatablockDesc>, dispatcher: CoroutineDispatcher) {
        val parts = coroutineScope {
            blocks
                .map { block -> async(dispatcher) { prepareParts(block) } }
                .awaitAll()
        }
        blocks.forEachIndexed { index, block -> prepared[block.uid] = parts[index] }
    }

    fun finishPreparing() {
        prepared.clear()
        files.clear()
        bakedFiles.clear()
    }

    fun build(block: DatablockDesc): DatablockGeometry? {
        val parts = (prepared[block.uid] ?: prepareParts(block)).map(::uploadPart)
        if (parts.isEmpty()) return null
        created += parts
        return DatablockGeometry(parts = parts, isProcedural = block.procedural != null)
    }

    fun reshape(
        part: GeometryPart,
        positions: ByteBuffer,
        normals: FloatBuffer?,
        tangents: ByteBuffer? = null,
    ) {
        val positionFloats = positions.duplicate().order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer()
        val count = positionFloats.remaining() / 3
        val data = part.data
        if (count != data.positions.size / 3) return
        val pooledPositions = copyToPooledBuffer(positions)
        part.vertices.setBufferAt(
            engine,
            0,
            pooledPositions,
            0,
            pooledPositions.remaining(),
            runInline,
        ) { releaseUploadBuffer(pooledPositions) }
        if (tangents != null && tangents.remaining() == count * QUAT_BYTES) {
            val pooledTangents = copyToPooledBuffer(tangents)
            part.vertices.setBufferAt(
                engine,
                1,
                pooledTangents,
                0,
                pooledTangents.remaining(),
                runInline,
            ) { releaseUploadBuffer(pooledTangents) }
            return
        }
        val validNormals = normals?.takeIf { buffer -> buffer.remaining() == positionFloats.remaining() }
        val quats = computeSurfaceOrientation(
            count = count,
            positions = positionFloats,
            normals = validNormals,
            uvs = data.uvBuffer?.duplicate(),
            tangents = null,
            indices = data.indexBuffer.duplicate(),
        )
        part.vertices.setBufferAt(
            engine,
            1,
            quats,
        )
    }

    override fun close() {
        uploadPool.clear()
        created.forEach { part ->
            engine.destroyVertexBuffer(part.vertices)
            engine.destroyIndexBuffer(part.indices)
        }
        created.clear()
    }

    private companion object {
        const val LOG_TAG = "SceneKitGeometry"
        const val BAKED_MAGIC = 0x314D4B53
        const val BAKED_VERSION = 1
        const val BAKED_FLAG_ORIENT_WITH_UVS = 1
        const val BAKED_FLAG_HAS_QUATS = 2
        const val BAKED_BOUNDS_AT = 16
        const val BOUNDS_SIZE = 6
        const val QUAT_BYTES = 4 * Short.SIZE_BYTES
        const val MIN_POOL_BYTES = 4096
        const val MAX_POOL_PER_BUCKET = 4
    }
}
