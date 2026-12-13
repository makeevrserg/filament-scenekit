package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Box
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.IndexBuffer
import com.google.android.filament.MaterialInstance
import com.google.android.filament.RenderableManager
import com.google.android.filament.Scene
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import com.google.android.filament.VertexBuffer
import com.sun.jna.Pointer
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.util.computeFloatBufferBounds
import ru.astrainteractive.scenekit.core.util.computeSurfaceOrientation
import ru.astrainteractive.scenekit.core.util.copyToDirectBuffer
import ru.astrainteractive.scenekit.core.util.sliceLittleEndianRegion
import ru.astrainteractive.scenekit.core.util.sliceRegion
import sceneapi.v1.LSystemFrame
import sceneapi.v1.Pulses
import uniffi.sk_ffi.GeometryView
import uniffi.sk_ffi.SkCore
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.IntBuffer

internal class GeneratedMesh(
    private val engine: Engine,
    private val scene: Scene,
    private val materials: MaterialLibrary,
    private val skipped: Set<String>,
    private val receivesShadows: Boolean,
    val id: String,
    val node: Int,
    val slot: Int,
) : AutoCloseable {
    private var buffers: MeshBuffers? = null
    private var renderable: MeshRenderable? = null
    private var flowBinding: FlowBinding? = null
    private var pulseBuffer: PulseBuffer? = null
    private var appliedPulses = UNSET_PULSES
    private val pulseSampler = TextureSampler(
        TextureSampler.MinFilter.NEAREST,
        TextureSampler.MagFilter.NEAREST,
        TextureSampler.WrapMode.CLAMP_TO_EDGE,
    )

    var epoch: ULong = 0uL
        private set

    private fun destroyRenderable() {
        val current = renderable ?: return
        renderable = null
        if (current.isInScene) scene.remove(current.entity)
        engine.destroyEntity(current.entity)
        EntityManager.get().destroy(current.entity)
    }

    private fun allocate(count: Int, indexCount: Int) {
        destroyRenderable()
        val previous = buffers
        buffers = null
        previous?.let { existing ->
            engine.destroyVertexBuffer(existing.vertices)
            engine.destroyIndexBuffer(existing.indices)
        }
        val vertexCapacity = maxOf(MIN_VERTICES, count.times(GROWTH).toInt())
        val indexCapacity = maxOf(MIN_VERTICES, indexCount.times(GROWTH).toInt())
        val vertexBuffer = buildMeshVertexBuffer(
            engine = engine,
            vertexCount = vertexCapacity,
            includeFlowAttribute = true,
        )
        val indexBuffer = try {
            val colors = ByteBuffer.allocateDirect(vertexCapacity * Int.SIZE_BYTES).order(ByteOrder.nativeOrder())
            repeat(vertexCapacity) { colors.putInt(WHITE) }
            colors.flip()
            vertexBuffer.setBufferAt(
                engine,
                2,
                colors,
            )
            IndexBuffer.Builder()
                .indexCount(indexCapacity)
                .bufferType(IndexBuffer.Builder.IndexType.UINT)
                .build(engine)
        } catch (t: Throwable) {
            engine.destroyVertexBuffer(vertexBuffer)
            throw t
        }
        buffers = MeshBuffers(
            vertices = vertexBuffer,
            indices = indexBuffer,
            vertexCapacity = vertexCapacity,
            indexCapacity = indexCapacity,
        )
    }

    private fun buildRenderable(wanted: List<String?>) {
        destroyRenderable()
        val allocated = buffers ?: return
        val entity = EntityManager.get().create()
        engine.transformManager.create(entity)
        val builder = RenderableManager.Builder(wanted.size)
            .boundingBox(
                Box(
                    0f,
                    0f,
                    0f,
                    1f,
                    1f,
                    1f,
                ),
            )
            .culling(false)
            .receiveShadows(receivesShadows)
        wanted.forEachIndexed { index, materialId ->
            builder.geometry(
                index,
                RenderableManager.PrimitiveType.TRIANGLES,
                allocated.vertices,
                allocated.indices,
                0,
                0,
            )
            val instance = if (materialId == null) {
                null
            } else if (index == 0 && materials.catalog.hasFlow(materialId)) {
                flowBinding?.instance ?: materials.instantiate(
                    id = materialId,
                    kind = MeshKind.FLOW,
                    instanceTransforms = null,
                )?.also { created ->
                    flowBinding = FlowBinding(materialId = materialId, instance = created)
                }
            } else {
                materials.resolveSharedInstance(materialId, MeshKind.GENERATED)
            }
            if (instance != null) builder.material(index, instance)
        }
        builder.build(engine, entity)
        renderable = MeshRenderable(
            entity = entity,
            materials = wanted,
            isInScene = false,
        )
    }

    private fun uploadVertexData(
        vertexBuffer: VertexBuffer,
        geometry: GeometryView,
        data: ByteBuffer,
        count: Int,
        positions: FloatBuffer,
        normals: FloatBuffer,
        uvs: FloatBuffer,
        triangles: IntBuffer,
    ) {
        val positionsBuffer = data.sliceLittleEndianRegion(geometry.positions).copyToDirectBuffer()
        val tangentsBuffer = computeSurfaceOrientation(
            count = count,
            positions = positions,
            normals = normals,
            uvs = uvs,
            tangents = null,
            indices = triangles,
        )
        val uvBytes = if (uvs.remaining() >= count * 2) {
            data.sliceLittleEndianRegion(geometry.uvs).copyToDirectBuffer()
        } else {
            ByteBuffer.allocateDirect(count * 2 * Float.SIZE_BYTES)
        }
        val flowBytes = if (geometry.flow.length.toInt() == count * FLOW_BYTES) {
            data.sliceLittleEndianRegion(geometry.flow).copyToDirectBuffer()
        } else {
            ByteBuffer.allocateDirect(count * FLOW_BYTES)
        }
        vertexBuffer.setBufferAt(
            engine,
            0,
            positionsBuffer,
        )
        vertexBuffer.setBufferAt(
            engine,
            1,
            tangentsBuffer,
        )
        vertexBuffer.setBufferAt(
            engine,
            3,
            uvBytes,
        )
        vertexBuffer.setBufferAt(
            engine,
            4,
            flowBytes,
        )
    }

    private fun updateGeometry(geometry: GeometryView, data: ByteBuffer) {
        epoch = geometry.epoch
        val positions = data.sliceLittleEndianRegion(geometry.positions).asFloatBuffer()
        val normals = data.sliceLittleEndianRegion(geometry.normals).asFloatBuffer()
        val uvs = data.sliceLittleEndianRegion(geometry.uvs).asFloatBuffer()
        val triangles = data.sliceLittleEndianRegion(geometry.indices).asIntBuffer()
        val count = positions.remaining() / 3
        val trunk = geometry.groups.firstOrNull()?.material
        val wanted = geometry.groups.map { group ->
            (group.material ?: trunk)?.takeIf { materialId -> materialId !in skipped }
        }
        val isEmptyGeometry = geometry.lines || count == 0 || !triangles.hasRemaining()
        if (isEmptyGeometry || normals.remaining() != positions.remaining()) {
            renderable?.takeIf(MeshRenderable::isInScene)?.let { current ->
                scene.remove(current.entity)
                renderable = current.copy(isInScene = false)
            }
            return
        }
        val currentBuffers = buffers
        val fitsVertices = currentBuffers != null && count <= currentBuffers.vertexCapacity
        val fitsIndices = currentBuffers != null && triangles.remaining() <= currentBuffers.indexCapacity
        if (!fitsVertices || !fitsIndices) allocate(count, triangles.remaining())
        if (renderable == null || renderable?.materials != wanted) buildRenderable(wanted)
        val allocated = buffers ?: return
        val currentRenderable = renderable ?: return
        uploadVertexData(
            vertexBuffer = allocated.vertices,
            geometry = geometry,
            data = data,
            count = count,
            positions = positions,
            normals = normals,
            uvs = uvs,
            triangles = triangles,
        )
        allocated.indices.setBuffer(engine, data.sliceLittleEndianRegion(geometry.indices).copyToDirectBuffer())
        val renderables = engine.renderableManager
        val instance = renderables.getInstance(currentRenderable.entity)
        geometry.groups.forEachIndexed { index, group ->
            val drawn = if (wanted[index] != null) group.indexCount.toInt() else 0
            renderables.setGeometryAt(
                instance,
                index,
                RenderableManager.PrimitiveType.TRIANGLES,
                allocated.vertices,
                allocated.indices,
                group.indexStart.toInt(),
                drawn,
            )
        }
        renderables.setAxisAlignedBoundingBox(instance, computeFloatBufferBounds(positions))
    }

    private fun updatePulses(
        table: Pulses?,
        revision: Long,
        data: ByteBuffer,
    ) {
        val instance = flowBinding?.instance ?: return
        if (revision == appliedPulses) return
        appliedPulses = revision
        val currentPulse = pulseBuffer
        val capacity = (table?.capacity ?: currentPulse?.capacity ?: 0).coerceIn(1, PULSE_CAPACITY_MAX)
        val activePulse = if (currentPulse == null || capacity != currentPulse.capacity) {
            val created = materials.instanceUploader.buildInstanceTexture(capacity, PULSE_COLUMNS)
            instance.setParameter(
                PULSES,
                created,
                pulseSampler,
            )
            val next = PulseBuffer(texture = created, capacity = capacity)
            pulseBuffer = next
            currentPulse?.let { previous -> materials.instanceUploader.releaseTexture(previous.texture) }
            next
        } else {
            currentPulse
        }
        val count = minOf(
            table?.count ?: 0,
            capacity,
            (table?.rows?.length ?: 0) / PULSE_ROW_BYTES,
        )
        val filled = count * PULSE_ROW_BYTES
        val rows = table?.rows?.let { span -> data.sliceRegion(span.offset, filled) } ?: ByteBuffer.allocate(0)
        materials.instanceUploader.uploadInstances(
            texture = activePulse.texture,
            rows = rows,
            bytes = capacity * PULSE_ROW_BYTES,
        )
        instance.setParameter("pulseCount", count.toFloat())
        instance.setParameter("pulseLength", table?.length ?: 0f)
        instance.setParameter("pulseTail", table?.tail ?: 0f)
        instance.setParameter("pulseSpread", table?.spread ?: 0f)
    }

    fun invalidate() {
        epoch = 0uL
        appliedPulses = UNSET_PULSES
    }

    fun applyFrameState(
        state: LSystemFrame?,
        core: SkCore,
        data: ByteBuffer,
        nodeState: SceneNodeState,
        isVisibilityPass: Boolean,
    ) {
        val isReshaped = (state?.epoch ?: 0L).toULong() != epoch
        if (isReshaped) {
            core.lsystemGeometry(id)?.let { view ->
                val buffer = Pointer(view.address.toLong()).getByteBuffer(0, view.length.toLong())
                updateGeometry(view, buffer)
            }
        }
        updatePulses(
            table = state?.pulses,
            revision = state?.pulses_revision ?: 0L,
            data = data,
        )
        val currentRenderable = renderable ?: return
        val isPlaced = isReshaped || isVisibilityPass || nodeState.nodeChanged.getOrElse(node) { false }
        if (isPlaced && nodeState.readWorld(node)) {
            val transforms = engine.transformManager
            transforms.setTransform(transforms.getInstance(currentRenderable.entity), nodeState.matrix)
            val isShown = nodeState.isVisible(node)
            if (isShown != currentRenderable.isInScene) {
                if (isShown) scene.addEntity(currentRenderable.entity) else scene.remove(currentRenderable.entity)
                renderable = currentRenderable.copy(isInScene = isShown)
            }
        }
    }

    override fun close() {
        destroyRenderable()
        flowBinding?.let { binding -> materials.release(binding.materialId, binding.instance) }
        flowBinding = null
        pulseBuffer?.let { pulse -> materials.instanceUploader.releaseTexture(pulse.texture) }
        pulseBuffer = null
        buffers?.let { allocated ->
            engine.destroyVertexBuffer(allocated.vertices)
            engine.destroyIndexBuffer(allocated.indices)
        }
        buffers = null
    }

    private data class MeshBuffers(
        val vertices: VertexBuffer,
        val indices: IndexBuffer,
        val vertexCapacity: Int,
        val indexCapacity: Int,
    )

    private data class MeshRenderable(
        val entity: Int,
        val materials: List<String?>,
        val isInScene: Boolean,
    )

    private data class FlowBinding(
        val materialId: String,
        val instance: MaterialInstance,
    )

    private data class PulseBuffer(
        val texture: Texture,
        val capacity: Int,
    )

    private companion object {
        const val GROWTH = 1.5
        const val MIN_VERTICES = 1024
        const val WHITE = -1
        const val PULSES = "pulses"
        const val FLOW_BYTES = 4 * Float.SIZE_BYTES
        const val PULSE_COLUMNS = 2
        const val PULSE_ROW_BYTES = 2 * 4 * Float.SIZE_BYTES
        const val PULSE_CAPACITY_MAX = 256
        const val UNSET_PULSES = -1L
    }
}
