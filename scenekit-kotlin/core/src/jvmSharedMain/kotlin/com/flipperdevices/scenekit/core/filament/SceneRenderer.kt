package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.api.ImageDecoder
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.ManifestDatablock
import com.flipperdevices.scenekit.core.manifest.ManifestLight
import com.flipperdevices.scenekit.core.manifest.ManifestNode
import com.flipperdevices.scenekit.core.manifest.RenderOptions
import com.flipperdevices.scenekit.core.manifest.SceneCommands
import com.flipperdevices.scenekit.core.manifest.SceneManifest
import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.model.BindingValue
import com.flipperdevices.scenekit.core.stats.RenderBench
import com.flipperdevices.scenekit.core.util.asFloats
import com.flipperdevices.scenekit.core.util.asText
import com.flipperdevices.scenekit.core.util.float
import com.flipperdevices.scenekit.core.util.littleEndianBytes
import com.flipperdevices.scenekit.core.util.littleEndianFloats
import com.flipperdevices.scenekit.core.util.region
import com.google.android.filament.Camera
import com.google.android.filament.EntityManager
import com.google.android.filament.LightManager
import com.google.android.filament.MaterialInstance
import com.google.android.filament.RenderableManager
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import com.sun.jna.Pointer
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import okio.Buffer
import sceneapi.v1.Frame
import sceneapi.v1.GeneratorFrame
import sceneapi.v1.ModuleFrame
import sceneapi.v1.Property
import sceneapi.v1.Span
import uniffi.sk_ffi.FrameView
import uniffi.sk_ffi.SkCore

private const val DEGREES_PER_RADIAN = 180.0 / Math.PI
private const val MATRIX_SIZE = 16
private const val MAX_INSTANCE_ROWS = 16384
private const val DEFAULT_ASPECT = 9.0 / 16.0
private const val DEFAULT_SHUTTER = 1f / 125f
private const val DEFAULT_ISO = 100f
private const val FOUR_PI = (4 * Math.PI).toFloat()
private const val MIN_APERTURE = 0.5f
private const val MAX_APERTURE = 64f
private const val MIN_SHUTTER = 1f / 25000f
private const val MAX_SHUTTER = 60f

private class Drawable(val part: GeometryPart, val materialId: String, val instance: MaterialInstance)

private class MeshNode(val node: Int, val entity: Int) {
    var inScene = false
}

private class LightNode(val node: Int, val entity: Int, val light: ManifestLight, var intensity: Float) {
    var inScene = false
    var innerCone = light.innerCone
    var outerCone = light.outerCone
}

private class LightUpdate {
    var intensity: Float? = null
    var inner: Float? = null
    var outer: Float? = null
}

private class ModuleChunk(val entity: Int, val rows: Int, val texture: Texture, val drawables: List<Drawable>) {
    var inScene = false
}

private class ModuleInstances(val count: Int, val chunks: List<ModuleChunk>)

private class DeformedNode(val uid: String, val parts: List<GeometryPart>) {
    var signature: List<Float>? = null
}

internal class SceneRenderer(
    private val stage: SceneStage,
    private val folder: SceneFolder,
    decoder: ImageDecoder,
    private val options: RenderOptions = RenderOptions(),
) : AutoCloseable {
    private val engine = stage.engine
    private val scene = stage.scene
    private val camera = stage.camera
    private val manifestJson = folder.text("manifest.json")
    private val manifest = SceneManifest(manifestJson)
    private val core: SkCore = SkCore.load(manifestJson, false)
    private var data: ByteBuffer = ByteBuffer.allocate(0)
    private var frame: Frame = receive(core.frame())
    private val materials = MaterialLibrary(engine, folder, manifest, decoder)
    private val geometry = GeometryFactory(engine, folder, options)
    private val look = SceneLook(stage, manifest, folder, options)
    private val transforms = engine.transformManager
    private val entities = EntityManager.get()
    private val nodeIndex: Map<String, Int> = manifest.nodes.withIndex().associate { it.value.uid to it.index }
    private val geometryByDatablock = HashMap<String, DatablockGeometry?>()
    private val deformedUids: Set<String> = frame.deformers.map { it.node }.toSet()
    private val deformedNodes = mutableListOf<DeformedNode>()
    private val meshNodes = mutableListOf<MeshNode>()
    private val lightNodes = mutableListOf<LightNode>()
    private val modules = HashMap<String, ModuleInstances>()
    private val failedModules = HashSet<String>()
    private val generatedMeshes: List<GeneratedMesh> = frame.lsystems.mapNotNull { info ->
        nodeIndex[info.node]?.let { GeneratedMesh(engine, scene, materials, options.skippedMaterials, info.id, it) }
    }
    private val datablockScales = HashMap<String, FloatArray>()
    private val instanceSampler = TextureSampler(TextureSampler.MinFilter.NEAREST, TextureSampler.MagFilter.NEAREST, TextureSampler.WrapMode.CLAMP_TO_EDGE)
    private val matrix = FloatArray(MATRIX_SIZE)
    private val chunkRows = minOf(MAX_INSTANCE_ROWS, Texture.getMaxTextureSize(engine, Texture.Sampler.SAMPLER_2D))
    private var worlds = FloatArray(0)
    private var visible = ByteArray(0)
    private var aspect = DEFAULT_ASPECT
    private var yfov = (Math.PI / 3).toFloat()
    private var cameraNode = -1
    private var cameraId: String? = null

    var bench: RenderBench? = null

    val bindingSpecs: List<BindingSpec> get() = manifest.bindings

    init {
        manifest.nodes.forEachIndexed { index, node ->
            when (node.kind) {
                "mesh" -> buildMeshNode(index, node)
                "light" -> buildLightNode(index, node)
            }
        }
        cameraNode = manifest.nodes.indexOfFirst { it.kind == "camera" && it.camera == manifest.activeCamera }
            .takeIf { it >= 0 } ?: manifest.nodes.indexOfFirst { it.kind == "camera" }
        manifest.nodes.getOrNull(cameraNode)?.camera?.let { id ->
            cameraId = id
            manifest.cameras[id]?.let { yfov = it.yfov }
        }
        applyAperture(cameraId?.let(manifest.cameras::get)?.aperture ?: DEFAULT_APERTURE)
        updateProjection()
        options.withPrefix("prop.").forEach { (key, raw) ->
            val id = key.substringBefore('.')
            val path = key.substringAfter('.')
            materials.setProperty(id, path, raw.split(",").mapNotNull { it.toFloatOrNull() }.toFloatArray())
        }
        applyFrame()
        if (options.debug) logNodes()
    }

    private fun logNodes() {
        meshNodes.forEach { m ->
            val at = (m.node * MATRIX_SIZE + 12).let { worlds.slice(it..it + 2) }
            println("debug mesh ${manifest.nodes[m.node].name} visible=${isVisible(m.node)} inScene=${m.inScene} at=$at")
        }
        modules.forEach { (key, module) -> println("debug module $key count=${module.count} chunks=${module.chunks.size}") }
        println("debug renderables=${scene.renderableCount} lights=${scene.lightCount}")
    }

    fun setAspect(value: Double) {
        aspect = value
        updateProjection()
    }

    fun setBinding(name: String, value: BindingValue) {
        val command = SceneCommands.binding(name, value)
        runCatching { core.command(command.encode()) }.onFailure { println("binding $name refused: ${it.message}") }
    }

    fun fire(name: String) {
        runCatching { core.command(SceneCommands.fire(name).encode()) }.onFailure { println("trigger $name refused: ${it.message}") }
    }

    fun propertySummary(filter: String): String = frame.properties
        .filter { it.pointer.contains(filter) }
        .mapNotNull { property -> property.components()?.let { property.pointer to it } }
        .joinToString(" ") { (pointer, values) -> "$pointer=${values.joinToString(",") { v -> "%.3f".format(v) }}" }

    fun layerStates(): String = frame.layer_states.joinToString(" ") { "${it.layer}=${it.state}" }

    fun restart() {
        core.command(SceneCommands.reset().encode())
        frame = receive(core.frame())
        deformedNodes.forEach { it.signature = null }
        generatedMeshes.forEach { it.invalidate() }
        applyFrame()
    }

    fun step(dt: Float) {
        val probe = bench
        val start = System.nanoTime()
        val view = core.tick(dt)
        val ticked = System.nanoTime()
        frame = receive(view)
        if (probe != null) {
            probe.tickNs += ticked - start
            probe.ffiNs += System.nanoTime() - ticked
            probe.ffiCalls++
            probe.ffiBytes += view.messageLength.toLong() + view.dataLength.toLong()
        }
        applyFrame()
    }

    private fun receive(view: FrameView): Frame {
        data = Pointer(view.dataAddress.toLong()).getByteBuffer(0, view.dataLength.toLong())
        val message = Pointer(view.messageAddress.toLong()).getByteBuffer(0, view.messageLength.toLong())
        return Frame.ADAPTER.decode(Buffer().apply { write(message) })
    }

    private fun Span?.floats(): FloatBuffer {
        if (this == null) return FloatBuffer.allocate(0)
        return data.region(offset, length).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer()
    }

    private fun Property.components(): List<Double>? =
        number?.let { listOf(it) } ?: flag?.let { listOf(if (it) 1.0 else 0.0) } ?: vector?.components

    private inline fun <T> ffi(bytes: (T) -> Int, call: () -> T): T {
        val probe = bench ?: return call()
        val start = System.nanoTime()
        val result = call()
        probe.ffiNs += System.nanoTime() - start
        probe.ffiCalls++
        probe.ffiBytes += bytes(result)
        return result
    }

    private fun applyProperties() {
        val lightUpdates = HashMap<String, LightUpdate>()
        frame.properties.forEach { property ->
            val values = property.components() ?: return@forEach
            applyPointer(property.pointer, FloatArray(values.size) { i -> values[i].toFloat() }, lightUpdates)
        }
        lightUpdates.forEach { (id, update) -> applyLightUpdate(id, update) }
    }

    private fun applyPointer(pointer: String, value: FloatArray, lightUpdates: MutableMap<String, LightUpdate>) {
        val parts = pointer.trim('/').split('/')
        val kind = parts.firstOrNull() ?: return
        val first = value.firstOrNull() ?: return
        if (kind == "render_settings") {
            if (parts.drop(1).joinToString("/") == "tone_mapping/saturation") look.setSaturation(first)
            return
        }
        val id = parts.getOrNull(1) ?: return
        val property = parts.drop(2).joinToString("/")
        when (kind) {
            "materialOverrides" -> materials.setProperty(id, property, value)
            "lights" -> {
                val update = lightUpdates.getOrPut(id) { LightUpdate() }
                when (property) {
                    "intensity" -> update.intensity = first
                    "innerConeAngle" -> update.inner = first
                    "outerConeAngle" -> update.outer = first
                }
            }

            "cameras" -> if (property == "yfov" && id == cameraId && first != yfov) {
                yfov = first
                updateProjection()
            }

            "datablocks" -> applyDatablockProperty(id, property, first)
        }
    }

    private fun applyDatablockProperty(uid: String, property: String, value: Float) {
        val spec = manifest.datablocks[uid]?.procedural ?: return
        val scale = datablockScales.getOrPut(uid) { floatArrayOf(1f, 1f, 1f) }
        if (property == "procedural/radius") {
            val base = spec.float("radius", DEFAULT_RADIUS)
            if (base > 0f) scale.fill(value / base)
            return
        }
        val index = property.removePrefix("procedural/size/").toIntOrNull() ?: return
        val base = spec["size"].asFloats()?.getOrNull(index) ?: return
        if (base <= 0f) return
        val orientation = spec["orientation"].asText() ?: "posY"
        scale[planeAxis(orientation, index)] = value / base
    }

    private fun planeAxis(orientation: String, index: Int): Int = when (orientation) {
        "posX" -> if (index == 0) 1 else 2
        "negX" -> if (index == 0) 2 else 1
        "negZ" -> if (index == 0) 1 else 0
        "posZ" -> if (index == 0) 0 else 1
        else -> if (index == 0) 0 else 2
    }

    private fun applyLightUpdate(id: String, update: LightUpdate) {
        val lights = engine.lightManager
        lightNodes.filter { it.light.id == id }.forEach { node ->
            val instance = lights.getInstance(node.entity)
            update.intensity?.let { value ->
                val scaled = value * options.lightScale(id)
                if (scaled != node.intensity) {
                    node.intensity = scaled
                    setIntensity(instance, lights.getType(instance), scaled)
                }
            }
            val inner = update.inner ?: node.innerCone
            val outer = update.outer ?: node.outerCone
            if ((update.inner != null || update.outer != null) && (inner != node.innerCone || outer != node.outerCone)) {
                node.innerCone = inner
                node.outerCone = outer
                setCone(node, instance)
            }
        }
    }

    private fun setCone(node: LightNode, instance: Int) {
        engine.lightManager.setSpotLightCone(instance, node.innerCone, node.outerCone)
    }

    private fun setIntensity(instance: Int, type: LightManager.Type, value: Float) {
        val lights = engine.lightManager
        when (type) {
            LightManager.Type.DIRECTIONAL, LightManager.Type.SUN -> lights.setIntensity(instance, value)
            LightManager.Type.SPOT, LightManager.Type.FOCUSED_SPOT -> lights.setIntensityCandela(instance, value / FOUR_PI)
            else -> lights.setIntensityCandela(instance, value)
        }
    }

    private fun applyDeformers() {
        val signatures = frame.deformers.associate { it.node to it.signature }
        deformedNodes.forEach { node ->
            val signature = signatures[node.uid].orEmpty()
            if (signature == node.signature) return@forEach
            node.signature = signature
            node.parts.forEach { part ->
                val data = part.data
                val sent = data.positions.littleEndianBytes()
                val sentNormals = (data.normals ?: FloatArray(0)).littleEndianBytes()
                val bent = ffi({ sent.size + sentNormals.size + it.positions.size + it.normals.size }) { core.deformMesh(node.uid, sent, sentNormals) }
                geometry.reshape(part, bent.positions.littleEndianFloats(), bent.normals.littleEndianFloats().takeIf { it.isNotEmpty() })
            }
        }
    }

    private fun geometryFor(block: ManifestDatablock): DatablockGeometry? = geometryByDatablock.getOrPut(block.uid) { geometry.build(block) }

    private fun buildMeshNode(index: Int, node: ManifestNode) {
        if (node.uid in manifest.clonerSources && !options.drawClonerSources) return
        val block = node.datablock?.let(manifest.datablocks::get) ?: return
        val built = if (node.uid in deformedUids) {
            geometry.build(block)?.also { deformedNodes += DeformedNode(node.uid, it.parts) }
        } else {
            geometryFor(block)
        }
        val geo = built ?: return
        val kind = if (geo.procedural) MeshKind.GENERATED else MeshKind.IMPORTED
        val drawables = geo.parts.mapNotNull { part ->
            val id = part.materialId?.takeIf { it !in options.skippedMaterials } ?: return@mapNotNull null
            materials.shared(id, kind)?.let { Drawable(part, id, it) }
        }
        if (drawables.isEmpty()) {
            println("mesh node ${node.name} has no drawable material")
            return
        }
        val entity = renderable(drawables, null)
        meshNodes += MeshNode(index, entity)
    }

    private fun buildLightNode(index: Int, node: ManifestNode) {
        val light = node.light?.let(manifest.lights::get) ?: return
        val type = when (light.type) {
            "point" -> LightManager.Type.POINT
            "spot" -> LightManager.Type.SPOT
            else -> LightManager.Type.DIRECTIONAL
        }
        val entity = entities.create()
        transforms.create(entity)
        val lights = engine.lightManager
        LightManager.Builder(type).direction(0f, 0f, -1f).castShadows(options.number("lightshadow.${light.id}")?.let { it > 0f } ?: light.castShadows ?: (type == LightManager.Type.DIRECTIONAL)).build(engine, entity)
        val instance = lights.getInstance(entity)
        lights.setColor(instance, light.color[0], light.color[1], light.color[2])
        if (type == LightManager.Type.SPOT) lights.setSpotLightCone(instance, light.innerCone, light.outerCone)
        val intensity = light.intensity * options.lightScale(light.id)
        setIntensity(instance, type, intensity)
        (options.number("lightrange.${light.id}") ?: light.range.takeIf { it > 0f })?.let { lights.setFalloff(instance, it) }
        if (options.debug) println("debug light ${light.id} type=$type set=$intensity get=${lights.getIntensity(instance)} cone=${light.innerCone}/${light.outerCone}")
        lightNodes += LightNode(index, entity, light, intensity)
    }

    private fun renderable(drawables: List<Drawable>, instances: Int?): Int {
        val entity = entities.create()
        transforms.create(entity)
        val shadows = drawables.none { materials.blending(it.materialId) == "add" }
        val builder = RenderableManager.Builder(drawables.size)
            .boundingBox(drawables.first().part.box)
            .culling(false)
            .castShadows(shadows)
            .receiveShadows(shadows)
        drawables.forEachIndexed { i, d ->
            builder.geometry(i, RenderableManager.PrimitiveType.TRIANGLES, d.part.vertices, d.part.indices)
            builder.material(i, d.instance)
        }
        instances?.let { builder.instances(it) }
        builder.build(engine, entity)
        return entity
    }

    private fun buildModule(datablock: String, count: Int): ModuleInstances? {
        val block = manifest.datablocks[datablock] ?: return null
        val geo = geometryFor(block) ?: return null
        val chunks = (0 until count step chunkRows).mapNotNull { start ->
            val rows = minOf(chunkRows, count - start)
            val texture = materials.createInstanceTexture(rows)
            val drawables = geo.parts.mapNotNull { part ->
                val id = part.materialId?.takeIf { it !in options.skippedMaterials } ?: return@mapNotNull null
                materials.instantiate(id, MeshKind.INSTANCED, texture, instanceSampler)?.let { Drawable(part, id, it) }
            }
            if (drawables.isEmpty()) {
                materials.releaseTexture(texture)
                return@mapNotNull null
            }
            ModuleChunk(renderable(drawables, rows), rows, texture, drawables)
        }
        return if (chunks.isEmpty()) null else ModuleInstances(count, chunks)
    }

    private fun destroyModule(module: ModuleInstances) {
        module.chunks.forEach { chunk ->
            scene.remove(chunk.entity)
            engine.destroyEntity(chunk.entity)
            entities.destroy(chunk.entity)
            chunk.drawables.forEach { materials.release(it.materialId, it.instance) }
            materials.releaseTexture(chunk.texture)
        }
    }

    private fun applyFrame() {
        applyProperties()
        applyDeformers()
        val nodeFloats = frame.node_worlds.floats()
        if (worlds.size != nodeFloats.remaining()) worlds = FloatArray(nodeFloats.remaining())
        nodeFloats.get(worlds)
        visible = frame.node_visible.toByteArray()
        meshNodes.forEach { m ->
            setWorld(m.entity, m.node, manifest.nodes[m.node].datablock?.let(datablockScales::get))
            m.inScene = toggle(m.entity, m.inScene, isVisible(m.node))
        }
        lightNodes.forEach { l ->
            setWorld(l.entity, l.node)
            l.inScene = toggle(l.entity, l.inScene, isVisible(l.node))
        }
        if (cameraNode >= 0 && (cameraNode + 1) * MATRIX_SIZE <= worlds.size) {
            worlds.copyInto(matrix, 0, cameraNode * MATRIX_SIZE, (cameraNode + 1) * MATRIX_SIZE)
            camera.setModelMatrix(matrix)
        }
        val present = HashSet<String>()
        frame.generators.forEach { generator ->
            generator.modules.forEach { module -> updateModule(generator, module, present) }
        }
        modules.keys.filter { it !in present }.forEach { key -> modules.remove(key)?.let(::destroyModule) }
        val lsystems = frame.lsystems.associateBy { it.id }
        generatedMeshes.forEach { mesh ->
            val state = lsystems[mesh.id]
            if ((state?.epoch ?: 0L).toULong() != mesh.epoch) {
                ffi({ it?.length?.toInt() ?: 0 }) { core.lsystemGeometry(mesh.id) }?.let { view ->
                    mesh.update(view, Pointer(view.address.toLong()).getByteBuffer(0, view.length.toLong()))
                }
            }
            mesh.pulses(state?.pulses, data)
            if ((mesh.node + 1) * MATRIX_SIZE <= worlds.size) {
                mesh.place(worlds.copyOfRange(mesh.node * MATRIX_SIZE, (mesh.node + 1) * MATRIX_SIZE), isVisible(mesh.node))
            }
        }
    }

    private fun updateModule(generator: GeneratorFrame, module: ModuleFrame, present: MutableSet<String>) {
        val count = module.count
        if (count == 0) return
        val node = nodeIndex[generator.node] ?: return
        val key = "${generator.id}/${module.symbol}"
        val existing = modules[key]
        if (existing != null && existing.count != count) {
            destroyModule(existing)
            modules.remove(key)
        }
        val attempt = "$key#$count"
        if (attempt in failedModules) return
        val target = modules[key] ?: buildModule(module.datablock, count)?.also { modules[key] = it }
        if (target == null) {
            failedModules += attempt
            println("generator module $key has nothing to draw")
            return
        }
        present += key
        val rows = module.transforms.floats()
        bench?.let { it.instances += count }
        val scale = datablockScales[module.datablock]
        val edit = scale?.let { s -> { values: FloatBuffer -> scaleColumns(values, s) } }
        var offset = 0
        val show = isVisible(node)
        target.chunks.forEach { chunk ->
            val size = chunk.rows * MATRIX_SIZE
            if (offset + size <= rows.limit()) {
                val started = System.nanoTime()
                materials.uploadInstances(chunk.texture, rows.region(offset, size), edit)
                bench?.let {
                    it.uploadNs += System.nanoTime() - started
                    it.uploadBytes += size * Float.SIZE_BYTES
                }
            }
            offset += size
            setWorld(chunk.entity, node)
            chunk.inScene = toggle(chunk.entity, chunk.inScene, show)
        }
    }

    private fun scaleColumns(values: FloatBuffer, scale: FloatArray) {
        for (offset in 0 until values.limit() step MATRIX_SIZE) {
            for (column in 0 until 3) {
                for (row in 0 until 4) {
                    val i = offset + column * 4 + row
                    values.put(i, values.get(i) * scale[column])
                }
            }
        }
    }

    private fun scaleColumns(values: FloatArray, offset: Int, scale: FloatArray) {
        for (column in 0 until 3) {
            for (row in 0 until 4) values[offset + column * 4 + row] *= scale[column]
        }
    }

    private fun isVisible(node: Int): Boolean = node < visible.size && visible[node].toInt() != 0

    private fun toggle(entity: Int, current: Boolean, show: Boolean): Boolean {
        if (show == current) return current
        if (show) scene.addEntity(entity) else scene.remove(entity)
        return show
    }

    private fun setWorld(entity: Int, node: Int, scale: FloatArray? = null) {
        if ((node + 1) * MATRIX_SIZE > worlds.size) return
        worlds.copyInto(matrix, 0, node * MATRIX_SIZE, (node + 1) * MATRIX_SIZE)
        if (scale != null) scaleColumns(matrix, 0, scale)
        transforms.setTransform(transforms.getInstance(entity), matrix)
    }

    private fun applyAperture(fNumber: Float) {
        val n = fNumber.coerceIn(MIN_APERTURE, MAX_APERTURE)
        val scale = (n * n) / (DEFAULT_APERTURE * DEFAULT_APERTURE)
        val shutter = (DEFAULT_SHUTTER * scale).coerceIn(MIN_SHUTTER, MAX_SHUTTER)
        camera.setExposure(n, shutter, DEFAULT_ISO * DEFAULT_SHUTTER * scale / shutter)
    }

    private fun updateProjection() {
        val limits = cameraId?.let(manifest.cameras::get)
        camera.setProjection(
            yfov * DEGREES_PER_RADIAN,
            aspect,
            (limits?.near ?: DEFAULT_NEAR).toDouble(),
            (limits?.far ?: DEFAULT_FAR).toDouble(),
            Camera.Fov.VERTICAL,
        )
    }

    override fun close() {
        engine.flushAndWait()
        modules.values.forEach(::destroyModule)
        modules.clear()
        generatedMeshes.forEach(GeneratedMesh::close)
        meshNodes.forEach {
            scene.remove(it.entity)
            engine.destroyEntity(it.entity)
            entities.destroy(it.entity)
        }
        lightNodes.forEach {
            scene.remove(it.entity)
            engine.destroyEntity(it.entity)
            entities.destroy(it.entity)
        }
        look.close()
        geometry.close()
        materials.close()
        core.close()
    }

    private companion object {
        const val DEFAULT_APERTURE = 16f
        const val DEFAULT_NEAR = 0.1f
        const val DEFAULT_RADIUS = 0.5f
        const val DEFAULT_FAR = 1000f
    }
}
