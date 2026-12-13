package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.util.region
import com.google.android.filament.Box
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.IndexBuffer
import com.google.android.filament.MaterialInstance
import com.google.android.filament.RenderableManager
import com.google.android.filament.Scene
import com.google.android.filament.SurfaceOrientation
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import com.google.android.filament.VertexBuffer
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.IntBuffer
import sceneapi.v1.Pulses
import uniffi.sk_ffi.ByteRange
import uniffi.sk_ffi.GeometryView

private const val GROWTH = 1.5
private const val MIN_VERTICES = 1024
private const val WHITE = -1
private const val PULSES = "pulses"
private const val FLOW_BYTES = 4 * Float.SIZE_BYTES
private const val PULSE_COLUMNS = 2
private const val PULSE_ROW_BYTES = 2 * 4 * Float.SIZE_BYTES
private const val PULSE_CAPACITY_MAX = 256
private const val UNSET_PULSES = -1L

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
    private var inScene = false
    private var flowInstance: MaterialInstance? = null
    private var flowMaterial: String? = null
    private var pulseTexture: Texture? = null
    private var pulseCapacity = 0
    private var appliedPulses = UNSET_PULSES
    private val pulseSampler = TextureSampler(TextureSampler.MinFilter.NEAREST, TextureSampler.MagFilter.NEAREST, TextureSampler.WrapMode.CLAMP_TO_EDGE)
    var epoch = 0uL
        private set

    fun update(geometry: GeometryView, data: ByteBuffer) {
        epoch = geometry.epoch
        val positions = data.region(geometry.positions).asFloatBuffer()
        val normals = data.region(geometry.normals).asFloatBuffer()
        val uvs = data.region(geometry.uvs).asFloatBuffer()
        val triangles = data.region(geometry.indices).asIntBuffer()
        val count = positions.remaining() / 3
        val trunk = geometry.groups.firstOrNull()?.material
        val wanted = geometry.groups.map { (it.material ?: trunk)?.takeIf { id -> id !in skipped } }
        if (geometry.lines || count == 0 || !triangles.hasRemaining() || normals.remaining() != positions.remaining()) {
            hide()
            return
        }
        if (count > vertexCapacity || triangles.remaining() > indexCapacity) allocate(count, triangles.remaining())
        if (entity == 0 || wanted != groupMaterials) buildRenderable(wanted)
        val vb = vertices ?: return
        val ib = indices ?: return
        vb.setBufferAt(engine, 0, copy(data.region(geometry.positions)))
        vb.setBufferAt(engine, 1, tangents(count, positions, normals, uvs, triangles))
        vb.setBufferAt(engine, 3, if (uvs.remaining() >= count * 2) copy(data.region(geometry.uvs)) else ByteBuffer.allocateDirect(count * 2 * Float.SIZE_BYTES))
        vb.setBufferAt(engine, 4, if (geometry.flow.length.toInt() == count * FLOW_BYTES) copy(data.region(geometry.flow)) else ByteBuffer.allocateDirect(count * FLOW_BYTES))
        ib.setBuffer(engine, copy(data.region(geometry.indices)))
        val renderables = engine.renderableManager
        val instance = renderables.getInstance(entity)
        geometry.groups.forEachIndexed { i, group ->
            val drawn = if (wanted[i] != null) group.indexCount.toInt() else 0
            renderables.setGeometryAt(instance, i, RenderableManager.PrimitiveType.TRIANGLES, vb, ib, group.indexStart.toInt(), drawn)
        }
        renderables.setAxisAlignedBoundingBox(instance, bounds(positions))
    }

    fun invalidate() {
        epoch = 0uL
        appliedPulses = UNSET_PULSES
    }

    fun pulses(table: Pulses?, revision: Long, data: ByteBuffer) {
        val instance = flowInstance ?: return
        if (revision == appliedPulses) return
        appliedPulses = revision
        val capacity = (table?.capacity ?: pulseCapacity).coerceIn(1, PULSE_CAPACITY_MAX)
        if (pulseTexture == null || capacity != pulseCapacity) {
            val previous = pulseTexture
            pulseTexture = materials.createInstanceTexture(capacity, PULSE_COLUMNS).also { instance.setParameter(PULSES, it, pulseSampler) }
            pulseCapacity = capacity
            previous?.let(materials::releaseTexture)
        }
        val count = minOf(table?.count ?: 0, capacity, (table?.rows?.length ?: 0) / PULSE_ROW_BYTES)
        val filled = count * PULSE_ROW_BYTES
        val rows = table?.rows?.let { span -> data.region(span.offset, filled) } ?: ByteBuffer.allocate(0)
        pulseTexture?.let { texture -> materials.uploadInstances(texture, rows, capacity * PULSE_ROW_BYTES) }
        instance.setParameter("pulseCount", count.toFloat())
        instance.setParameter("pulseLength", table?.length ?: 0f)
        instance.setParameter("pulseTail", table?.tail ?: 0f)
        instance.setParameter("pulseSpread", table?.spread ?: 0f)
    }

    fun place(transform: FloatArray, show: Boolean) {
        if (entity == 0) return
        val transforms = engine.transformManager
        transforms.setTransform(transforms.getInstance(entity), transform)
        if (show != inScene) {
            if (show) scene.addEntity(entity) else scene.remove(entity)
            inScene = show
        }
    }

    private fun hide() {
        if (inScene) scene.remove(entity)
        inScene = false
    }

    private fun allocate(count: Int, indexCount: Int) {
        destroyRenderable()
        vertices?.let(engine::destroyVertexBuffer)
        indices?.let(engine::destroyIndexBuffer)
        vertexCapacity = maxOf(MIN_VERTICES, (count * GROWTH).toInt())
        indexCapacity = maxOf(MIN_VERTICES, (indexCount * GROWTH).toInt())
        val vb = VertexBuffer.Builder().bufferCount(5).vertexCount(vertexCapacity)
            .attribute(VertexBuffer.VertexAttribute.POSITION, 0, VertexBuffer.AttributeType.FLOAT3, 0, 0)
            .attribute(VertexBuffer.VertexAttribute.TANGENTS, 1, VertexBuffer.AttributeType.SHORT4, 0, 0)
            .normalized(VertexBuffer.VertexAttribute.TANGENTS)
            .attribute(VertexBuffer.VertexAttribute.COLOR, 2, VertexBuffer.AttributeType.UBYTE4, 0, 0)
            .normalized(VertexBuffer.VertexAttribute.COLOR)
            .attribute(VertexBuffer.VertexAttribute.UV0, 3, VertexBuffer.AttributeType.FLOAT2, 0, 0)
            .attribute(VertexBuffer.VertexAttribute.CUSTOM0, 4, VertexBuffer.AttributeType.FLOAT4, 0, 0)
            .build(engine)
        val colors = ByteBuffer.allocateDirect(vertexCapacity * Int.SIZE_BYTES).order(ByteOrder.nativeOrder())
        repeat(vertexCapacity) { colors.putInt(WHITE) }
        colors.flip()
        vb.setBufferAt(engine, 2, colors)
        vertices = vb
        indices = IndexBuffer.Builder().indexCount(indexCapacity).bufferType(IndexBuffer.Builder.IndexType.UINT).build(engine)
    }

    private fun buildRenderable(wanted: List<String?>) {
        destroyRenderable()
        val vb = vertices ?: return
        val ib = indices ?: return
        entity = EntityManager.get().create()
        engine.transformManager.create(entity)
        val builder = RenderableManager.Builder(wanted.size).boundingBox(Box(0f, 0f, 0f, 1f, 1f, 1f)).culling(false).receiveShadows(receivesShadows)
        wanted.forEachIndexed { i, id ->
            builder.geometry(i, RenderableManager.PrimitiveType.TRIANGLES, vb, ib, 0, 0)
            val instance = id?.let { if (i == 0 && materials.hasFlow(it)) createFlow(it) else materials.shared(it, MeshKind.GENERATED) }
            if (instance != null) builder.material(i, instance)
        }
        builder.build(engine, entity)
        groupMaterials = wanted
    }

    private fun createFlow(id: String): MaterialInstance? {
        flowInstance?.let { return it }
        val instance = materials.instantiate(id, MeshKind.FLOW, null) ?: return null
        flowInstance = instance
        flowMaterial = id
        return instance
    }

    private fun destroyRenderable() {
        if (entity == 0) return
        if (inScene) scene.remove(entity)
        inScene = false
        engine.destroyEntity(entity)
        EntityManager.get().destroy(entity)
        entity = 0
    }

    private fun tangents(count: Int, positions: FloatBuffer, normals: FloatBuffer, uvs: FloatBuffer, triangles: IntBuffer): ByteBuffer {
        val out = ByteBuffer.allocateDirect(count * 4 * Short.SIZE_BYTES).order(ByteOrder.nativeOrder())
        val builder = SurfaceOrientation.Builder().vertexCount(count).normals(normals)
        if (uvs.remaining() >= count * 2) {
            builder.uvs(uvs).positions(positions).triangleCount(triangles.remaining() / 3).triangles_uint32(triangles)
        }
        val orientation = builder.build()
        orientation.getQuatsAsShort(out.asShortBuffer())
        orientation.destroy()
        return out
    }

    private fun ByteBuffer.region(range: ByteRange): ByteBuffer = region(range.offset.toInt(), range.length.toInt()).order(ByteOrder.LITTLE_ENDIAN)

    private fun copy(source: ByteBuffer): ByteBuffer = ByteBuffer.allocateDirect(source.remaining()).order(ByteOrder.nativeOrder()).put(source).also { it.flip() }

    private fun bounds(positions: FloatBuffer): Box {
        val min = floatArrayOf(Float.MAX_VALUE, Float.MAX_VALUE, Float.MAX_VALUE)
        val max = floatArrayOf(-Float.MAX_VALUE, -Float.MAX_VALUE, -Float.MAX_VALUE)
        for (i in 0 until positions.limit()) {
            min[i % 3] = minOf(min[i % 3], positions.get(i))
            max[i % 3] = maxOf(max[i % 3], positions.get(i))
        }
        return Box((min[0] + max[0]) / 2, (min[1] + max[1]) / 2, (min[2] + max[2]) / 2, (max[0] - min[0]) / 2, (max[1] - min[1]) / 2, (max[2] - min[2]) / 2)
    }

    override fun close() {
        destroyRenderable()
        flowInstance?.let { materials.release(flowMaterial.orEmpty(), it) }
        flowInstance = null
        pulseTexture?.let(materials::releaseTexture)
        pulseTexture = null
        vertices?.let(engine::destroyVertexBuffer)
        indices?.let(engine::destroyIndexBuffer)
        vertices = null
        indices = null
    }
}
