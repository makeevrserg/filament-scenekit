package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Box
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.IndexBuffer
import com.google.android.filament.Material
import com.google.android.filament.MaterialInstance
import com.google.android.filament.RenderTarget
import com.google.android.filament.RenderableManager
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import com.google.android.filament.VertexBuffer
import com.google.android.filament.View
import com.google.android.filament.Viewport
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal class MotionPass(
    private val engine: Engine,
    material: Material,
    table: Texture,
    rows: Int,
) : AutoCloseable {
    private val entities = EntityManager.get()
    private val renderable = entities.create()
    private val cameraEntity = entities.create()
    private val camera = engine.createCamera(cameraEntity)
    private val scene = engine.createScene()
    private val vertices = VertexBuffer.Builder()
        .vertexCount(TRIANGLE_VERTICES)
        .bufferCount(1)
        .attribute(VertexBuffer.VertexAttribute.POSITION, 0, VertexBuffer.AttributeType.FLOAT4, 0, VERTEX_BYTES)
        .build(engine)
    private val indices = IndexBuffer.Builder()
        .indexCount(TRIANGLE_VERTICES)
        .bufferType(IndexBuffer.Builder.IndexType.USHORT)
        .build(engine)
    private val instance: MaterialInstance = material.createInstance(INSTANCE_NAME)

    val output: Texture = Texture.Builder()
        .width(OUTPUT_COLUMNS)
        .height(rows)
        .levels(1)
        .sampler(Texture.Sampler.SAMPLER_2D)
        .format(Texture.InternalFormat.RGBA32F)
        .usage(Texture.Usage.COLOR_ATTACHMENT or Texture.Usage.SAMPLEABLE)
        .build(engine)
    private val target = RenderTarget.Builder()
        .texture(RenderTarget.AttachmentPoint.COLOR, output)
        .build(engine)
    val view: View = engine.createView()
    var isEnabled: Boolean = true

    fun setUniforms(values: FloatArray) {
        instance.setParameter(
            MOTION_UNIFORMS,
            MaterialInstance.FloatElement.FLOAT4,
            values,
            0,
            values.size / FLOAT4_SIZE,
        )
    }

    override fun close() {
        engine.destroyView(view)
        engine.destroyScene(scene)
        engine.destroyEntity(renderable)
        entities.destroy(renderable)
        engine.destroyCameraComponent(cameraEntity)
        entities.destroy(cameraEntity)
        engine.destroyMaterialInstance(instance)
        engine.destroyVertexBuffer(vertices)
        engine.destroyIndexBuffer(indices)
        engine.destroyRenderTarget(target)
        engine.destroyTexture(output)
    }

    init {
        vertices.setBufferAt(engine, 0, directBuffer(TRIANGLE.size * Float.SIZE_BYTES).apply { asFloatBuffer().put(TRIANGLE) })
        indices.setBuffer(engine, directBuffer(TRIANGLE_VERTICES * Short.SIZE_BYTES).apply { asShortBuffer().put(INDICES) })
        instance.setParameter(
            INSTANCE_TRANSFORMS,
            table,
            TextureSampler(TextureSampler.MinFilter.NEAREST, TextureSampler.MagFilter.NEAREST, TextureSampler.WrapMode.CLAMP_TO_EDGE),
        )
        RenderableManager.Builder(1)
            .geometry(0, RenderableManager.PrimitiveType.TRIANGLES, vertices, indices, 0, TRIANGLE_VERTICES)
            .material(0, instance)
            .boundingBox(Box(0f, 0f, 0f, 1f, 1f, 1f))
            .culling(false)
            .castShadows(false)
            .receiveShadows(false)
            .build(engine, renderable)
        scene.addEntity(renderable)
        view.scene = scene
        view.camera = camera
        view.setRenderTarget(target)
        view.viewport = Viewport(0, 0, OUTPUT_COLUMNS, rows)
        view.isPostProcessingEnabled = false
        view.isShadowingEnabled = false
        view.antiAliasing = View.AntiAliasing.NONE
        view.dithering = View.Dithering.NONE
        view.isFrustumCullingEnabled = false
    }

    private companion object {
        const val INSTANCE_NAME = "motionPass"
        const val INSTANCE_TRANSFORMS = "instanceTransforms"
        const val MOTION_UNIFORMS = "motion"
        const val FLOAT4_SIZE = 4
        const val OUTPUT_COLUMNS = 4
        const val TRIANGLE_VERTICES = 3
        const val VERTEX_BYTES = 16
        val TRIANGLE = floatArrayOf(-1f, -1f, 0f, 1f, 3f, -1f, 0f, 1f, -1f, 3f, 0f, 1f)
        val INDICES = shortArrayOf(0, 1, 2)

        fun directBuffer(bytes: Int): ByteBuffer = ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
    }
}
