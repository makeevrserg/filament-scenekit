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
    private var vertices: VertexBuffer? = null
    private var indices: IndexBuffer? = null
    private var vertexCapacity = 0
    private var indexCapacity = 0
    private var entity = 0
    private var groupMaterials: List<String?> = emptyList()
    private var isInScene = false
    private var flowInstance: MaterialInstance? = null
    private var flowMaterial: String? = null
    private var pulseTexture: Texture? = null
    private var pulseCapacity = 0
    private var appliedPulses = UNSET_PULSES
    private val pulseSampler = TextureSampler(
        TextureSampler.MinFilter.NEAREST,
        TextureSampler.MagFilter.NEAREST,
        TextureSampler.WrapMode.CLAMP_TO_EDGE,
    )

    var epoch: ULong = 0uL
        private set

    private fun destroyRenderable() {
        if (entity == 0) return
        if (isInScene) scene.remove(entity)
        isInScene = false
        engine.destroyEntity(entity)
        EntityManager.get().destroy(entity)
        entity = 0
    }

    private fun allocate(count: Int, indexCount: Int) {
        destroyRenderable()
        vertices?.let(engine::destroyVertexBuffer)
        indices?.let(engine::destroyIndexBuffer)
        vertexCapacity = maxOf(MIN_VERTICES, count.times(GROWTH).toInt())
        indexCapacity = maxOf(MIN_VERTICES, indexCount.times(GROWTH).toInt())
        val vertexBuffer = buildMeshVertexBuffer(
            engine = engine,
            vertexCount = vertexCapacity,
            includeFlowAttribute = true,
        )
        val colors = ByteBuffer.allocateDirect(vertexCapacity * Int.SIZE_BYTES).order(ByteOrder.nativeOrder())
        repeat(vertexCapacity) { colors.putInt(WHITE) }
        colors.flip()
        vertexBuffer.setBufferAt(
            engine,
            2,
            colors,
        )
        vertices = vertexBuffer
        indices = IndexBuffer.Builder()
            .indexCount(indexCapacity)
            .bufferType(IndexBuffer.Builder.IndexType.UINT)
            .build(engine)
    }

    private fun buildRenderable(wanted: List<String?>) {
        destroyRenderable()
        val vertexBuffer = vertices ?: return
        val indexBuffer = indices ?: return
        entity = EntityManager.get().create()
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
                vertexBuffer,
                indexBuffer,
                0,
                0,
            )
            val instance = if (materialId == null) {
                null
            } else if (index == 0 && materials.catalog.hasFlow(materialId)) {
                val existing = flowInstance
                if (existing != null) {
                    existing
                } else {
                    val created = materials.instantiate(
                        id = materialId,
                        kind = MeshKind.FLOW,
                        instanceTransforms = null,
                    )
                    if (created != null) {
                        flowInstance = created
                        flowMaterial = materialId
                    }
                    created
                }
            } else {
                materials.resolveSharedInstance(materialId, MeshKind.GENERATED)
            }
            if (instance != null) builder.material(index, instance)
        }
        builder.build(engine, entity)
        groupMaterials = wanted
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
            if (isInScene) scene.remove(entity)
            isInScene = false
            return
        }
        if (count > vertexCapacity || triangles.remaining() > indexCapacity) allocate(count, triangles.remaining())
        if (entity == 0 || wanted != groupMaterials) buildRenderable(wanted)
        val vertexBuffer = vertices ?: return
        val indexBuffer = indices ?: return
        uploadVertexData(
            vertexBuffer = vertexBuffer,
            geometry = geometry,
            data = data,
            count = count,
            positions = positions,
            normals = normals,
            uvs = uvs,
            triangles = triangles,
        )
        indexBuffer.setBuffer(engine, data.sliceLittleEndianRegion(geometry.indices).copyToDirectBuffer())
        val renderables = engine.renderableManager
        val instance = renderables.getInstance(entity)
        geometry.groups.forEachIndexed { index, group ->
            val drawn = if (wanted[index] != null) group.indexCount.toInt() else 0
            renderables.setGeometryAt(
                instance,
                index,
                RenderableManager.PrimitiveType.TRIANGLES,
                vertexBuffer,
                indexBuffer,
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
        val instance = flowInstance ?: return
        if (revision == appliedPulses) return
        appliedPulses = revision
        val capacity = (table?.capacity ?: pulseCapacity).coerceIn(1, PULSE_CAPACITY_MAX)
        if (pulseTexture == null || capacity != pulseCapacity) {
            val previous = pulseTexture
            val created = materials.instanceUploader.buildInstanceTexture(capacity, PULSE_COLUMNS)
            instance.setParameter(
                PULSES,
                created,
                pulseSampler,
            )
            pulseTexture = created
            pulseCapacity = capacity
            previous?.let(materials.instanceUploader::releaseTexture)
        }
        val count = minOf(
            table?.count ?: 0,
            capacity,
            (table?.rows?.length ?: 0) / PULSE_ROW_BYTES,
        )
        val filled = count * PULSE_ROW_BYTES
        val rows = table?.rows?.let { span -> data.sliceRegion(span.offset, filled) } ?: ByteBuffer.allocate(0)
        pulseTexture?.let { texture ->
            materials.instanceUploader.uploadInstances(
                texture = texture,
                rows = rows,
                bytes = capacity * PULSE_ROW_BYTES,
            )
        }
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
        val isPlaced = isReshaped || isVisibilityPass || nodeState.nodeChanged.getOrElse(node) { false }
        if (isPlaced && nodeState.readWorld(node) && entity != 0) {
            val transforms = engine.transformManager
            transforms.setTransform(transforms.getInstance(entity), nodeState.matrix)
            val isShown = nodeState.isVisible(node)
            if (isShown != isInScene) {
                if (isShown) scene.addEntity(entity) else scene.remove(entity)
                isInScene = isShown
            }
        }
    }

    override fun close() {
        destroyRenderable()
        flowInstance?.let { instance -> materials.release(flowMaterial.orEmpty(), instance) }
        flowInstance = null
        pulseTexture?.let(materials.instanceUploader::releaseTexture)
        pulseTexture = null
        vertices?.let(engine::destroyVertexBuffer)
        indices?.let(engine::destroyIndexBuffer)
        vertices = null
        indices = null
    }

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
