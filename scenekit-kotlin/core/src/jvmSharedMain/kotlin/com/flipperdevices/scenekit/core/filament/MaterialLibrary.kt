package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.api.ImageDecoder
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.SceneManifest
import com.flipperdevices.scenekit.core.util.asArray
import com.flipperdevices.scenekit.core.util.asBoolean
import com.flipperdevices.scenekit.core.util.asDouble
import com.flipperdevices.scenekit.core.util.asFloats
import com.flipperdevices.scenekit.core.util.asObject
import com.flipperdevices.scenekit.core.util.asText
import com.flipperdevices.scenekit.core.util.direct
import com.flipperdevices.scenekit.core.util.float
import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.MaterialInstance
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executor
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject

internal enum class MeshKind { GENERATED, IMPORTED, INSTANCED, FLOW }

internal class UniformSpec(val name: String, val type: String, val default: FloatArray)

internal class SamplerSpec(val name: String, val type: String, val srgb: Boolean, val width: Int, val height: Int, val textures: List<Int>)

internal class MaterialParams(
    val id: String,
    val uniforms: List<UniformSpec>,
    val samplers: List<SamplerSpec>,
    val paths: Map<String, String>,
    val blending: String,
)

private class MaterialState(val params: MaterialParams) {
    val specs: Map<String, UniformSpec> = params.uniforms.associateBy { it.name }
    val values: MutableMap<String, FloatArray> = params.uniforms.associate { it.name to it.default.copyOf() }.toMutableMap()
    val instances = mutableListOf<MaterialInstance>()
}

internal class MaterialLibrary(
    private val engine: Engine,
    private val folder: SceneFolder,
    private val manifest: SceneManifest,
    private val decoder: ImageDecoder,
) : AutoCloseable {
    private val materials = HashMap<String, Material?>()
    private val states = HashMap<String, MaterialState?>()
    private val imageArrays = HashMap<String, Texture>()
    private val sharedInstances = HashMap<String, MaterialInstance?>()
    private val everyInstance = mutableListOf<MaterialInstance>()
    private val everyTexture = mutableListOf<Texture>()
    private val repeatSampler = TextureSampler(TextureSampler.MinFilter.LINEAR_MIPMAP_LINEAR, TextureSampler.MagFilter.LINEAR, TextureSampler.WrapMode.REPEAT)
    private val fallbackArray: Texture by lazy { solidArray() }
    private val uploadBuffers = ConcurrentHashMap<Int, ConcurrentLinkedQueue<ByteBuffer>>()
    private val runInline = Executor { it.run() }

    fun blending(id: String): String = state(id)?.params?.blending.orEmpty()

    fun hasMaterial(id: String): Boolean = folder.exists("materials/$id.params.json")

    fun hasFlow(id: String): Boolean = folder.exists("materials/$id.flow.filamat")

    fun shared(id: String, kind: MeshKind): MaterialInstance? = sharedInstances.getOrPut("$id|$kind") { instantiate(id, kind, null) }

    fun instantiate(id: String, kind: MeshKind, instanceTransforms: Texture?, instanceSampler: TextureSampler? = null): MaterialInstance? {
        val state = state(id) ?: return null
        val file = fileFor(id, kind)
        val material = material(file) ?: return null
        val instance = material.createInstance(file)
        state.specs.values.forEach { spec -> write(instance, spec, state.values.getValue(spec.name)) }
        state.params.samplers.filter { it.type == "sampler2dArray" }.forEach { sampler ->
            if (material.hasParameter(sampler.name)) instance.setParameter(sampler.name, imageArray(sampler), repeatSampler)
        }
        if (instanceTransforms != null && instanceSampler != null && material.hasParameter(INSTANCE_TRANSFORMS)) {
            instance.setParameter(INSTANCE_TRANSFORMS, instanceTransforms, instanceSampler)
        }
        state.instances += instance
        everyInstance += instance
        return instance
    }

    fun release(id: String, instance: MaterialInstance) {
        state(id)?.instances?.remove(instance)
        everyInstance.remove(instance)
        engine.destroyMaterialInstance(instance)
    }

    fun setProperty(id: String, path: String, value: FloatArray) {
        val state = state(id) ?: return
        val uniform = state.params.paths[path] ?: return
        val spec = state.specs[uniform] ?: return
        if (state.values[uniform]?.contentEquals(value) == true) return
        state.values[uniform] = value.copyOf()
        state.instances.forEach { write(it, spec, value) }
    }

    fun createInstanceTexture(rows: Int, columns: Int = INSTANCE_COLUMNS): Texture {
        val texture = Texture.Builder()
            .width(columns).height(rows).levels(1)
            .sampler(Texture.Sampler.SAMPLER_2D)
            .format(Texture.InternalFormat.RGBA32F)
            .usage(Texture.Usage.DEFAULT)
            .build(engine)
        everyTexture += texture
        return texture
    }

    fun uploadInstances(texture: Texture, matrices: FloatArray) {
        val buffer = ByteBuffer.allocateDirect(matrices.size * Float.SIZE_BYTES).order(ByteOrder.nativeOrder())
        buffer.asFloatBuffer().put(matrices)
        texture.setImage(engine, 0, Texture.PixelBufferDescriptor(buffer, Texture.Format.RGBA, Texture.Type.FLOAT))
    }

    fun uploadInstances(texture: Texture, rows: FloatBuffer, edit: ((FloatBuffer) -> Unit)?) {
        val bytes = rows.remaining() * Float.SIZE_BYTES
        val free = uploadBuffers.computeIfAbsent(bytes) { ConcurrentLinkedQueue() }
        val buffer = free.poll() ?: ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
        val floats = buffer.asFloatBuffer().put(rows)
        edit?.invoke(floats)
        texture.setImage(engine, 0, Texture.PixelBufferDescriptor(buffer, Texture.Format.RGBA, Texture.Type.FLOAT, 1, 0, 0, 0, runInline) { free.offer(buffer) })
    }

    fun releaseTexture(texture: Texture) {
        everyTexture.remove(texture)
        engine.destroyTexture(texture)
    }

    private fun write(instance: MaterialInstance, spec: UniformSpec, v: FloatArray) {
        if (!instance.material.hasParameter(spec.name)) return
        when (spec.type) {
            "float" -> instance.setParameter(spec.name, v.getOrElse(0) { 0f })
            "float3" -> instance.setParameter(spec.name, v.getOrElse(0) { 0f }, v.getOrElse(1) { 0f }, v.getOrElse(2) { 0f })
            "float4" -> instance.setParameter(spec.name, v.getOrElse(0) { 0f }, v.getOrElse(1) { 0f }, v.getOrElse(2) { 0f }, v.getOrElse(3) { 1f })
        }
    }

    private fun fileFor(id: String, kind: MeshKind): String = when (kind) {
        MeshKind.INSTANCED -> "$id.instanced"
        MeshKind.FLOW -> "$id.flow"
        MeshKind.IMPORTED -> if (folder.exists("materials/$id.mesh.filamat")) "$id.mesh" else id
        MeshKind.GENERATED -> id
    }

    private fun material(file: String): Material? = materials.getOrPut(file) {
        if (!folder.exists("materials/$file.filamat")) {
            println("material file missing: materials/$file.filamat")
            return@getOrPut null
        }
        val buffer = direct(folder.bytes("materials/$file.filamat"))
        Material.Builder().payload(buffer, buffer.remaining()).build(engine)
    }

    private fun state(id: String): MaterialState? = states.getOrPut(id) {
        if (!hasMaterial(id)) {
            println("material params missing: materials/$id.params.json")
            return@getOrPut null
        }
        MaterialState(parseParams(id, Json.parseToJsonElement(folder.text("materials/$id.params.json"))))
    }

    private fun parseParams(id: String, root: JsonElement): MaterialParams {
        val o = root.jsonObject
        val uniforms = o["uniforms"].asArray().mapNotNull { it.asObject() }.map { u ->
            val raw = u["default"]
            UniformSpec(
                name = u["name"].asText().orEmpty(),
                type = u["type"].asText().orEmpty(),
                default = raw.asFloats() ?: floatArrayOf(raw.asDouble()?.toFloat() ?: 0f),
            )
        }
        val samplers = o["samplers"].asArray().mapNotNull { it.asObject() }.map { s ->
            SamplerSpec(
                name = s["name"].asText().orEmpty(),
                type = s["type"].asText().orEmpty(),
                srgb = s["srgb"].asBoolean() ?: false,
                width = s["width"].asDouble()?.toInt() ?: 1,
                height = s["height"].asDouble()?.toInt() ?: 1,
                textures = s["textures"].asArray().mapNotNull { it.asDouble()?.toInt() },
            )
        }
        val paths = o["paths"].asObject().orEmpty().mapNotNull { (key, value) ->
            value.asObject()?.get("uniform").asText()?.let { key to it }
        }.toMap()
        return MaterialParams(id, uniforms, samplers, paths, o["blending"].asText().orEmpty())
    }

    private fun imageArray(sampler: SamplerSpec): Texture =
        imageArrays.getOrPut("${sampler.srgb}:${sampler.width}x${sampler.height}:${sampler.textures}") { buildImageArray(sampler) }

    private fun buildImageArray(sampler: SamplerSpec): Texture {
        if (sampler.textures.isEmpty()) return fallbackArray
        val texture = Texture.Builder()
            .width(sampler.width).height(sampler.height).depth(sampler.textures.size)
            .levels(MIP_LEVELS)
            .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
            .format(if (sampler.srgb) Texture.InternalFormat.SRGB8_A8 else Texture.InternalFormat.RGBA8)
            .usage(Texture.Usage.DEFAULT or Texture.Usage.GEN_MIPMAPPABLE)
            .build(engine)
        sampler.textures.forEachIndexed { layer, index ->
            val pixels = manifest.imageUri(index)?.let { decode(it, sampler.width, sampler.height) }
                ?: ByteArray(sampler.width * sampler.height * 4) { -1 }
            texture.setImage(
                engine, 0, 0, 0, layer, sampler.width, sampler.height, 1,
                Texture.PixelBufferDescriptor(direct(pixels), Texture.Format.RGBA, Texture.Type.UBYTE),
            )
        }
        texture.generateMipmaps(engine)
        everyTexture += texture
        return texture
    }

    private fun decode(uri: String, width: Int, height: Int): ByteArray? {
        if (!folder.exists(uri)) {
            println("image missing: $uri")
            return null
        }
        val image = decoder.decode(folder.bytes(uri)) ?: return null
        if (image.width != width || image.height != height) {
            println("image $uri is ${image.width}x${image.height}, array expects ${width}x$height")
            return null
        }
        return image.pixels
    }

    private fun solidArray(): Texture {
        val texture = Texture.Builder().width(1).height(1).depth(1).levels(1)
            .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
            .format(Texture.InternalFormat.RGBA8)
            .usage(Texture.Usage.DEFAULT)
            .build(engine)
        texture.setImage(
            engine, 0, 0, 0, 0, 1, 1, 1,
            Texture.PixelBufferDescriptor(direct(ByteArray(4) { -1 }), Texture.Format.RGBA, Texture.Type.UBYTE),
        )
        everyTexture += texture
        return texture
    }

    override fun close() {
        everyInstance.forEach(engine::destroyMaterialInstance)
        everyTexture.forEach(engine::destroyTexture)
        materials.values.filterNotNull().forEach(engine::destroyMaterial)
        everyInstance.clear()
        everyTexture.clear()
    }

    companion object {
        const val INSTANCE_COLUMNS = 4
        private const val INSTANCE_TRANSFORMS = "instanceTransforms"
        private const val MIP_LEVELS = 0xff
    }
}
