package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.api.ImageDecoder
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.stats.LoadTiming
import com.flipperdevices.scenekit.core.util.asArray
import com.flipperdevices.scenekit.core.util.asBoolean
import com.flipperdevices.scenekit.core.util.asDouble
import com.flipperdevices.scenekit.core.util.asFloats
import com.flipperdevices.scenekit.core.util.asObject
import com.flipperdevices.scenekit.core.util.asText
import com.flipperdevices.scenekit.core.util.direct
import com.flipperdevices.scenekit.core.util.readDirectOrNull
import com.flipperdevices.scenekit.core.util.region
import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import com.google.android.filament.MaterialInstance
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executor
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject

internal enum class MeshKind { GENERATED, IMPORTED, INSTANCED, FLOW, MOTION }

internal class UniformSpec(val name: String, val type: String, val default: FloatArray)

private class AstcArray(val layers: List<AstcImage>)

internal class SamplerSpec(val name: String, val type: String, val srgb: Boolean, val width: Int, val height: Int, val textures: List<Int>)

internal class MaterialParams(
    val id: String,
    val uniforms: List<UniformSpec>,
    val samplers: List<SamplerSpec>,
    val paths: Map<String, String>,
    val blending: String,
    val shaders: Map<String, String>,
    val shaderKeys: Map<String, String>,
)

private class ShaderMaterial(val file: String, val material: Material)

private class PendingLayer(val sampler: SamplerSpec, val layer: Int)

internal class CompileVariants(
    val scene: Int,
    val firstFrame: Int,
    val firstFrameConstants: Int,
    val firstFrameDepth: Int?,
)

internal class MaterialState(val params: MaterialParams) {
    val specs: Map<String, UniformSpec> = params.uniforms.associateBy { it.name }
    val values: MutableMap<String, FloatArray> = params.uniforms.associate { it.name to it.default.copyOf() }.toMutableMap()
    val uniforms = HashMap<String, MaterialUniform>()
    val instances = mutableListOf<MaterialInstance>()
}

internal class MaterialUniform(val state: MaterialState, val spec: UniformSpec) {
    var stored: FloatArray = state.values.getValue(spec.name)
}

private class PendingCompiles {
    private var count = 0
    private var lastCompiledAt: Long? = null

    fun add() {
        count++
    }

    fun finish(compiledAt: Long) {
        count--
        lastCompiledAt = maxOf(compiledAt, lastCompiledAt ?: compiledAt)
    }

    fun release() {
        count--
    }

    fun findCompletedAt(loadedAt: Long): Long? = if (count == 0) lastCompiledAt ?: loadedAt else null
}

internal class MaterialLibrary(
    private val sceneEngine: SceneEngine,
    private val folder: SceneFolder,
    private val paramsRoot: String,
    private val textureUris: List<String>,
    private val bakedTextureUris: List<String>,
    private val bakedAstcTextureUris: List<String>,
    private val decoder: ImageDecoder,
    private val compileVariants: CompileVariants,
    private val compileScope: CoroutineScope,
    private val timing: LoadTiming,
) : AutoCloseable {
    private val engine: Engine = sceneEngine.engine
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
    private val drawnCompiles = PendingCompiles()
    private val allCompiles = PendingCompiles()
    private var loadedAt: Long? = null
    private var isTrackingCompiles = true

    init {
        allCompiles.add()
    }

    fun blending(id: String): String = state(id)?.params?.blending.orEmpty()

    fun hasMaterial(id: String): Boolean = state(id) != null

    fun hasFlow(id: String): Boolean = state(id)?.params?.shaders?.containsKey(FLOW_SHADER) == true

    fun hasMotion(id: String): Boolean = state(id)?.params?.shaders?.containsKey(MOTION_SHADER) == true

    fun prepare(id: String, kind: MeshKind, priority: CompilerPriorityQueue) {
        val state = state(id) ?: return
        resolveShader(state.params, kind, priority)
    }

    suspend fun preloadImageArrays(dispatcher: CoroutineDispatcher) {
        val wanted = states.values.filterNotNull()
            .flatMap { state -> state.params.samplers.filter { sampler -> sampler.type == SAMPLER_ARRAY && sampler.textures.isNotEmpty() && isSamplerUsed(state, sampler) } }
            .distinctBy(::buildImageArrayKey)
            .filter { sampler -> buildImageArrayKey(sampler) !in imageArrays }
        val compressed = wanted.associateWith(::readAstcArray)
        compressed.forEach { (sampler, array) -> array?.let { imageArrays[buildImageArrayKey(sampler)] = uploadAstcArray(sampler, it) } }
        val samplers = wanted.filter { sampler -> compressed.getValue(sampler) == null }
        val layers = samplers.associateWith { sampler -> sampler.textures.mapTo(ArrayList()) { index -> readBakedLayer(sampler, index) } }
        val pending = layers.flatMap { (sampler, pixels) -> pixels.indices.filter { layer -> pixels[layer] == null }.map { layer -> PendingLayer(sampler, layer) } }
        if (pending.isNotEmpty()) {
            val decoded = coroutineScope { pending.map { layer -> async(dispatcher) { decodeLayer(layer.sampler, layer.sampler.textures[layer.layer]) } }.awaitAll() }
            pending.forEachIndexed { position, layer -> layers.getValue(layer.sampler)[layer.layer] = decoded[position] }
        }
        samplers.forEach { sampler ->
            val texture = createImageArray(sampler)
            layers.getValue(sampler).forEachIndexed { layer, pixels -> pixels?.let { uploaded -> uploadLayer(texture, sampler, layer, uploaded) } }
            imageArrays[buildImageArrayKey(sampler)] = finishImageArray(texture)
        }
    }

    fun finishLoading(hasDeferredWork: Boolean) {
        loadedAt = System.nanoTime()
        if (hasDeferredWork) reportCompiles() else finishTrackingCompiles()
    }

    fun finishDeferredLoading() {
        finishTrackingCompiles()
    }

    fun buildImageArrays(id: String) {
        val state = state(id) ?: return
        state.params.samplers
            .filter { sampler -> sampler.type == SAMPLER_ARRAY && sampler.textures.isNotEmpty() && isSamplerUsed(state, sampler) }
            .forEach(::imageArray)
    }

    fun shared(id: String, kind: MeshKind): MaterialInstance? = sharedInstances.getOrPut("$id|$kind") { instantiate(id, kind, null) }

    fun instantiate(id: String, kind: MeshKind, instanceTransforms: Texture?, instanceSampler: TextureSampler? = null): MaterialInstance? {
        val state = state(id) ?: return null
        val shader = resolveShader(state.params, kind, CompilerPriorityQueue.HIGH)
        if (shader == null) {
            println("material variant missing: $id $kind")
            return null
        }
        val material = shader.material
        val instance = material.createInstance(shader.file)
        state.specs.values.forEach { spec -> write(instance, spec, state.values.getValue(spec.name)) }
        state.params.samplers.filter { it.type == SAMPLER_ARRAY }.forEach { sampler ->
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

    fun findUniform(id: String, path: String): MaterialUniform? {
        val state = state(id) ?: return null
        val uniform = state.params.paths[path] ?: return null
        val spec = state.specs[uniform] ?: return null
        return state.uniforms.getOrPut(uniform) { MaterialUniform(state, spec) }
    }

    fun setProperty(id: String, path: String, value: FloatArray) {
        findUniform(id, path)?.let { uniform -> setUniform(uniform, value) }
    }

    fun setUniform(uniform: MaterialUniform, value: FloatArray) {
        if (uniform.stored.contentEquals(value)) return
        if (uniform.stored.size == value.size) {
            value.copyInto(uniform.stored)
        } else {
            uniform.stored = value.copyOf()
            uniform.state.values[uniform.spec.name] = uniform.stored
        }
        uniform.state.instances.forEach { write(it, uniform.spec, value) }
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

    fun uploadInstances(texture: Texture, rows: ByteBuffer, bytes: Int = rows.remaining()) {
        val free = uploadBuffers.computeIfAbsent(bytes) { ConcurrentLinkedQueue() }
        val buffer = free.poll() ?: ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
        buffer.clear()
        buffer.put(rows.duplicate())
        while (buffer.hasRemaining()) buffer.put(0)
        buffer.flip()
        texture.setImage(engine, 0, Texture.PixelBufferDescriptor(buffer, Texture.Format.RGBA, Texture.Type.FLOAT, 1, 0, 0, 0, runInline) { free.offer(buffer) })
    }

    fun uploadInstancePositions(texture: Texture, rows: ByteBuffer, count: Int): Int {
        val bytes = count * POSITION_BYTES
        val free = uploadBuffers.computeIfAbsent(bytes) { ConcurrentLinkedQueue() }
        val buffer = free.poll() ?: ByteBuffer.allocateDirect(bytes).order(ByteOrder.nativeOrder())
        buffer.clear()
        val source = rows.duplicate().order(ByteOrder.nativeOrder()).asLongBuffer()
        val target = buffer.asLongBuffer()
        for (row in 0 until count) {
            target.put(row * POSITION_LONGS, source.get(row * INSTANCE_ROW_LONGS + POSITION_LONG_OFFSET))
            target.put(row * POSITION_LONGS + 1, source.get(row * INSTANCE_ROW_LONGS + POSITION_LONG_OFFSET + 1))
        }
        buffer.limit(bytes)
        val descriptor = Texture.PixelBufferDescriptor(buffer, Texture.Format.RGBA, Texture.Type.FLOAT, 1, 0, 0, 0, runInline) { free.offer(buffer) }
        texture.setImage(engine, 0, INSTANCE_POSITION_COLUMN, 0, 1, count, descriptor)
        return bytes
    }

    fun setMotionUniforms(instance: MaterialInstance, values: FloatArray) {
        if (!instance.material.hasParameter(MOTION_UNIFORMS)) return
        instance.setParameter(MOTION_UNIFORMS, MaterialInstance.FloatElement.FLOAT4, values, 0, values.size / FLOAT4_SIZE)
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

    private fun selectShaderFiles(params: MaterialParams, kind: MeshKind): List<String> = when (kind) {
        MeshKind.INSTANCED -> listOfNotNull(params.shaders[INSTANCED_SHADER])
        MeshKind.MOTION -> listOfNotNull(params.shaders[MOTION_SHADER])
        MeshKind.FLOW -> listOfNotNull(params.shaders[FLOW_SHADER])
        MeshKind.IMPORTED -> listOfNotNull(params.shaders[MESH_SHADER], params.shaders[GENERATED_SHADER])
        MeshKind.GENERATED -> listOfNotNull(params.shaders[GENERATED_SHADER])
    }

    private fun resolveShader(params: MaterialParams, kind: MeshKind, priority: CompilerPriorityQueue): ShaderMaterial? =
        selectShaderFiles(params, kind).firstNotNullOfOrNull { file -> material(params, file, kind, priority)?.let { material -> ShaderMaterial(file, material) } }

    private fun material(params: MaterialParams, file: String, kind: MeshKind, priority: CompilerPriorityQueue): Material? = materials.getOrPut(file) {
        val path = "materials/$file.filamat"
        val material = sceneEngine.resolveMaterial(params.shaderKeys[file] ?: "${folder.name}/$file") { folder.readDirectOrNull(path) }
        if (material == null) println("material file missing: $path")
        material?.also { created -> compile(created, kind, priority) }
    }

    private fun compile(material: Material, kind: MeshKind, priority: CompilerPriorityQueue) {
        if (priority == CompilerPriorityQueue.LOW) {
            scheduleCompile(material, CompilerPriorityQueue.LOW, compileVariants.scene)
            return
        }
        val hasOwnDepthPrograms = kind == MeshKind.INSTANCED || kind == MeshKind.FLOW || kind == MeshKind.MOTION
        compileVariants.firstFrameDepth
            ?.takeIf { hasOwnDepthPrograms }
            ?.let { variants -> scheduleCompile(material, CompilerPriorityQueue.HIGH, variants) }
        selectUndrawnVariants(material).forEach { variants -> scheduleCompile(material, CompilerPriorityQueue.LOW, variants) }
        scheduleCompile(material, CompilerPriorityQueue.HIGH, compileVariants.firstFrame)
        if (compileVariants.firstFrame != compileVariants.scene) {
            scheduleCompile(material, CompilerPriorityQueue.LOW, compileVariants.scene)
        }
    }

    private fun selectUndrawnVariants(material: Material): List<Int> {
        val isUnlit = material.shading == Material.Shading.UNLIT
        val applicable = if (isUnlit) Material.UserVariantFilterBit.FOG else Material.UserVariantFilterBit.ALL
        val constants = compileVariants.firstFrameConstants and applicable
        return CONSTANT_VARIANTS
            .filter { bit -> constants and bit != 0 }
            .map { bit -> compileVariants.scene and bit.inv() }
    }

    private fun scheduleCompile(material: Material, priority: CompilerPriorityQueue, variants: Int) {
        if (!isTrackingCompiles) {
            material.compile(priority, variants, null, null)
            return
        }
        allCompiles.add()
        if (priority == CompilerPriorityQueue.HIGH) drawnCompiles.add()
        material.compile(priority, variants, runInline) {
            val compiledAt = System.nanoTime()
            compileScope.launch { finishCompile(priority, compiledAt) }
        }
    }

    private fun finishCompile(priority: CompilerPriorityQueue, compiledAt: Long) {
        allCompiles.finish(compiledAt)
        if (priority == CompilerPriorityQueue.HIGH) drawnCompiles.finish(compiledAt)
        reportCompiles()
    }

    private fun finishTrackingCompiles() {
        isTrackingCompiles = false
        allCompiles.release()
        reportCompiles()
    }

    private fun reportCompiles() {
        val loaded = loadedAt ?: return
        drawnCompiles.findCompletedAt(loaded)?.let(timing::markDrawnProgramsCompiled)
        allCompiles.findCompletedAt(loaded)?.let(timing::markAllProgramsCompiled)
    }

    private fun state(id: String): MaterialState? = states.getOrPut(id) {
        val path = "$paramsRoot/$id.params.json"
        val text = folder.readOrNull(path) { readUtf8() }
        if (text == null) {
            println("material params missing: $path")
            return@getOrPut null
        }
        MaterialState(parseParams(id, Json.parseToJsonElement(text)))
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
        val variants = o["variants"].asArray().mapNotNull { element -> element.asObject() }
        val shaders = buildMap<String, String> {
            variants.forEach { variant ->
                val kind = variant["kind"].asText()
                val file = variant["file"].asText()
                if (kind != null && file != null) put(kind, file.removeSuffix(MATERIAL_SOURCE_EXTENSION))
            }
        }
        val shaderKeys = buildMap<String, String> {
            variants.forEach { variant ->
                val file = variant["file"].asText()
                val key = variant["key"].asText()
                if (file != null && key != null) put(file.removeSuffix(MATERIAL_SOURCE_EXTENSION), key)
            }
        }
        return MaterialParams(id, uniforms, samplers, paths, o["blending"].asText().orEmpty(), shaders, shaderKeys)
    }

    private fun isSamplerUsed(state: MaterialState, sampler: SamplerSpec): Boolean =
        state.params.shaders.values.any { file -> materials[file]?.hasParameter(sampler.name) == true }

    private fun buildImageArrayKey(sampler: SamplerSpec): String = "${sampler.srgb}:${sampler.width}x${sampler.height}:${sampler.textures}"

    private fun imageArray(sampler: SamplerSpec): Texture = imageArrays.getOrPut(buildImageArrayKey(sampler)) { buildImageArray(sampler) }

    private fun buildImageArray(sampler: SamplerSpec): Texture {
        if (sampler.textures.isEmpty()) return fallbackArray
        readAstcArray(sampler)?.let { array -> return uploadAstcArray(sampler, array) }
        val texture = createImageArray(sampler)
        sampler.textures.forEachIndexed { layer, index -> uploadLayer(texture, sampler, layer, readBakedLayer(sampler, index) ?: decodeLayer(sampler, index)) }
        return finishImageArray(texture)
    }


    private fun createImageArray(sampler: SamplerSpec): Texture = Texture.Builder()
        .width(sampler.width).height(sampler.height).depth(sampler.textures.size)
        .levels(MIP_LEVELS)
        .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
        .format(if (sampler.srgb) Texture.InternalFormat.SRGB8_A8 else Texture.InternalFormat.RGBA8)
        .usage(Texture.Usage.DEFAULT or Texture.Usage.GEN_MIPMAPPABLE)
        .build(engine)

    private fun readAstcArray(sampler: SamplerSpec): AstcArray? {
        if (!sceneEngine.isAstcSupported) return null
        val layers = sampler.textures.map { index -> readAstcLayer(sampler, index) ?: return null }
        return AstcArray(layers)
    }

    private fun readAstcLayer(sampler: SamplerSpec, textureIndex: Int): AstcImage? {
        val uri = bakedAstcTextureUris.getOrNull(textureIndex)?.takeIf(String::isNotEmpty) ?: return null
        val file = folder.readDirectOrNull(uri) ?: return null
        return readAstcImage(file, sampler.width, sampler.height, sampler.srgb) ?: run {
            println("baked ASTC image $uri does not fit ${sampler.width}x${sampler.height} ${if (sampler.srgb) "sRGB" else "linear"} 4x4 with a full mip chain")
            null
        }
    }

    private fun uploadAstcArray(sampler: SamplerSpec, array: AstcArray): Texture {
        val compressedType = if (sampler.srgb) Texture.CompressedType.SRGB8_ALPHA8_ASTC_4x4 else Texture.CompressedType.RGBA_ASTC_4x4
        val texture = Texture.Builder()
            .width(sampler.width).height(sampler.height).depth(array.layers.size)
            .levels(array.layers.first().levels.size)
            .sampler(Texture.Sampler.SAMPLER_2D_ARRAY)
            .format(if (sampler.srgb) Texture.InternalFormat.SRGB8_ALPHA8_ASTC_4x4 else Texture.InternalFormat.RGBA_ASTC_4x4)
            .usage(Texture.Usage.DEFAULT)
            .build(engine)
        array.layers.forEachIndexed { layer, image ->
            image.levels.forEachIndexed { level, data ->
                texture.setImage(
                    engine, level, 0, 0, layer, levelSize(sampler.width, level), levelSize(sampler.height, level), 1,
                    Texture.PixelBufferDescriptor(data, compressedType, data.remaining()),
                )
            }
        }
        everyTexture += texture
        return texture
    }

    private fun decodeLayer(sampler: SamplerSpec, textureIndex: Int): ByteBuffer {
        val pixels = textureUris.getOrNull(textureIndex)?.takeIf(String::isNotEmpty)?.let { uri -> decode(uri, sampler.width, sampler.height) }
            ?: ByteArray(sampler.width * sampler.height * 4) { -1 }
        return direct(pixels)
    }

    private fun uploadLayer(texture: Texture, sampler: SamplerSpec, layer: Int, pixels: ByteBuffer) {
        texture.setImage(
            engine, 0, 0, 0, layer, sampler.width, sampler.height, 1,
            Texture.PixelBufferDescriptor(pixels, Texture.Format.RGBA, Texture.Type.UBYTE),
        )
    }

    private fun finishImageArray(texture: Texture): Texture {
        texture.generateMipmaps(engine)
        everyTexture += texture
        return texture
    }

    private fun readBakedLayer(sampler: SamplerSpec, textureIndex: Int): ByteBuffer? {
        val uri = bakedTextureUris.getOrNull(textureIndex)?.takeIf(String::isNotEmpty) ?: return null
        val file = folder.readDirectOrNull(uri)?.order(ByteOrder.LITTLE_ENDIAN)
        val isRgba8 = file != null && file.remaining() > KTX2_LEVEL_LENGTH_AT && KTX2_IDENTIFIER.indices.all { at -> file.get(at) == KTX2_IDENTIFIER[at] } &&
            file.getInt(KTX2_SUPERCOMPRESSION_AT) == 0
        val width = file?.getInt(KTX2_WIDTH_AT)
        val height = file?.getInt(KTX2_HEIGHT_AT)
        val length = file?.getLong(KTX2_LEVEL_LENGTH_AT)
        if (!isRgba8 || file == null || width != sampler.width || height != sampler.height || length != sampler.width.toLong() * sampler.height * RGBA_BYTES) {
            println("baked image $uri does not fit ${sampler.width}x${sampler.height} RGBA8")
            return null
        }
        return file.region(file.getLong(KTX2_LEVEL_OFFSET_AT).toInt(), length.toInt())
    }

    private fun decode(uri: String, width: Int, height: Int): ByteArray? {
        val bytes = folder.readOrNull(uri) { readByteArray() }
        if (bytes == null) {
            println("image missing: $uri")
            return null
        }
        val image = decoder.decode(bytes) ?: return null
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
        everyInstance.clear()
        everyTexture.clear()
    }

    companion object {
        const val INSTANCE_COLUMNS = 4
        private const val INSTANCE_POSITION_COLUMN = 3
        private const val POSITION_BYTES = 16
        private const val POSITION_LONGS = 2
        private const val INSTANCE_ROW_LONGS = 8
        private const val POSITION_LONG_OFFSET = 6
        private const val INSTANCE_TRANSFORMS = "instanceTransforms"
        private const val GENERATED_SHADER = "generated"
        private const val MESH_SHADER = "mesh"
        private const val INSTANCED_SHADER = "instanced"
        private const val FLOW_SHADER = "flow"
private const val MOTION_SHADER = "motion"
private const val MOTION_UNIFORMS = "motion"
private const val FLOAT4_SIZE = 4
        private const val MATERIAL_SOURCE_EXTENSION = ".mat"
        private const val MIP_LEVELS = 0xff
        private const val RGBA_BYTES = 4
        private const val KTX2_SUPERCOMPRESSION_AT = 44
        private const val KTX2_WIDTH_AT = 20
        private const val KTX2_HEIGHT_AT = 24
        private const val KTX2_LEVEL_OFFSET_AT = 80
        private const val KTX2_LEVEL_LENGTH_AT = 88
        private val KTX2_IDENTIFIER = byteArrayOf(0xAB.toByte(), 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB.toByte(), 0x0D, 0x0A, 0x1A, 0x0A)
        private const val SAMPLER_ARRAY = "sampler2dArray"
        private val CONSTANT_VARIANTS = listOf(
            Material.UserVariantFilterBit.DIRECTIONAL_LIGHTING,
            Material.UserVariantFilterBit.DYNAMIC_LIGHTING,
            Material.UserVariantFilterBit.FOG,
        )
    }
}
