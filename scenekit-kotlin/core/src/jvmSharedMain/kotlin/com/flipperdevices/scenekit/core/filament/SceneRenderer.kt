package com.flipperdevices.scenekit.core.filament

import com.flipperdevices.scenekit.core.api.ImageDecoder
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.manifest.RenderOptions
import com.flipperdevices.scenekit.core.manifest.SceneCommands
import com.flipperdevices.scenekit.core.manifest.toBindingSpec
import com.flipperdevices.scenekit.core.model.BindingSpec
import com.flipperdevices.scenekit.core.model.BindingValue
import com.flipperdevices.scenekit.core.stats.LoadStage
import com.flipperdevices.scenekit.core.stats.LoadTiming
import com.flipperdevices.scenekit.core.stats.RenderBench
import com.flipperdevices.scenekit.core.stats.formatNanosAsMillis
import com.flipperdevices.scenekit.core.util.littleEndianBytes
import com.flipperdevices.scenekit.core.util.littleEndianFloats
import com.flipperdevices.scenekit.core.util.region
import com.google.android.filament.EntityManager
import com.google.android.filament.LightManager
import com.google.android.filament.Material
import com.google.android.filament.MaterialInstance
import com.google.android.filament.RenderableManager
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import com.google.android.filament.View
import com.sun.jna.Pointer
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.FloatBuffer
import java.nio.LongBuffer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.yield
import okio.Buffer
import sceneapi.v1.CameraDesc
import sceneapi.v1.DatablockDesc
import sceneapi.v1.Frame
import sceneapi.v1.GeneratorFrame
import sceneapi.v1.LSystemDesc
import sceneapi.v1.LightDesc
import sceneapi.v1.LightType
import sceneapi.v1.ModuleFrame
import sceneapi.v1.MotionFrame
import sceneapi.v1.NodeDesc
import sceneapi.v1.NodeKind
import sceneapi.v1.Property
import sceneapi.v1.SceneDescription
import sceneapi.v1.Span
import uniffi.sk_ffi.FrameView
import uniffi.sk_ffi.SkCore

private const val MATRIX_SIZE = 16
private const val MAX_INSTANCE_ROWS = 16384
private const val LOAD_PARALLELISM = 3
private const val DEFAULT_SHUTTER = 1f / 125f
private const val DEFAULT_ISO = 100f
private const val FOUR_PI = (4 * Math.PI).toFloat()
private const val MIN_APERTURE = 0.5f
private const val MAX_APERTURE = 64f
private const val MIN_SHUTTER = 1f / 25000f
private const val MAX_SHUTTER = 60f
private const val UNSET_REVISION = -1L
private const val TEXEL_BYTES = 16
private const val PACKED_MANIFEST = "packed/manifest.json"
private const val SOURCE_MANIFEST = "manifest.json"
private const val PACKED_PARAMS_ROOT = "packed/materials"
private const val PARAMS_ROOT = "materials"
private const val BASIS_COLUMNS = 3
private const val ROW_LONGS = 8
private const val BASIS_LONGS = 6
private const val BASIS_RETRY_FRAMES = 30
private const val BASIS_COLUMNS_STRIDE = 4

private class LoadedCore(val core: SkCore, val isPacked: Boolean)

private class Drawable(val part: GeometryPart, val materialId: String, val instance: MaterialInstance)

private class MeshNode(val node: Int, val entity: Int) {
    var inScene = false
}

private class LightNode(val node: Int, val entity: Int, val light: LightDesc, var intensity: Float) {
    var inScene = false
    var innerCone = light.inner_cone
    var outerCone = light.outer_cone
}

private enum class LightField { INTENSITY, INNER_CONE, OUTER_CONE }

private class LightTarget(val nodes: List<LightNode>, val scale: Float) {
    var intensity: Float? = null
    var inner: Float? = null
    var outer: Float? = null

    fun update(field: LightField, value: Float) {
        when (field) {
            LightField.INTENSITY -> intensity = value
            LightField.INNER_CONE -> inner = value
            LightField.OUTER_CONE -> outer = value
        }
    }

    fun clearUpdate() {
        intensity = null
        inner = null
        outer = null
    }
}

private sealed interface PropertyRoute {
    data object Ignored : PropertyRoute

    data object Saturation : PropertyRoute

    data object CameraFov : PropertyRoute

    class MaterialOverride(val uniform: MaterialUniform) : PropertyRoute

    class Light(val target: LightTarget, val field: LightField) : PropertyRoute
}

private class ModuleChunk(val entity: Int, val rows: Int, val texture: Texture, val drawables: List<Drawable>) {
    var inScene = false
    var basis: LongArray? = null
    var basisRetryIn = 0
}

private class ModuleInstances(val count: Int, val datablock: Int?, val motionWidth: Int) {
    var chunks: List<ModuleChunk>? = null
    var revision = UNSET_REVISION
    var tableRevision = UNSET_REVISION
    var isCollapsed = false
}

private sealed interface DeferredTask {
    data class WarmMaterial(val id: String, val kind: MeshKind) : DeferredTask

    data class WarmImages(val id: String) : DeferredTask

    data class WarmLsystem(val recipe: LSystemDesc) : DeferredTask

    data class BuildMesh(val node: Int) : DeferredTask

    data class BuildModule(val generator: Int, val slot: Int) : DeferredTask

    data class BuildLsystem(val mesh: GeneratedMesh) : DeferredTask
}

private class DeformedNode(val node: Int, val uid: String, val parts: List<GeometryPart>) {
    var revision = UNSET_REVISION
}

internal class SceneRenderer(
    private val stage: SceneStage,
    private val folder: SceneFolder,
    decoder: ImageDecoder,
    loadJob: Job,
    compileScope: CoroutineScope,
    private val timing: LoadTiming,
    private val options: RenderOptions = RenderOptions(),
) : AutoCloseable {
    private val engine = stage.engine
    private val scene = stage.scene
    private val camera = stage.camera

    init {
        loadJob.ensureActive()
        timing.sceneName = folder.name
    }

    private val loadedCore: LoadedCore = loadCore()
    private val core: SkCore = loadedCore.core
    private val description: SceneDescription = timing.measure(LoadStage.DESCRIPTION) { SceneDescription.ADAPTER.decode(core.description()) }
    private val cameraNode: Int = description.camera_node ?: -1
    private val activeCamera: CameraDesc? = description.nodes.getOrNull(cameraNode)?.camera?.let(description.cameras::getOrNull)
    private val message = Buffer()
    private var data: ByteBuffer = ByteBuffer.allocate(0)
    private var dataAddress = 0L
    private var seenRevision = 0L
    private var isFullApplyPending = true
    private var frame: Frame = timing.measure(LoadStage.FIRST_FRAME) { decode(core.frame()) }
    private val loadDispatcher = Dispatchers.Default.limitedParallelism(LOAD_PARALLELISM)
    private val sceneLights: List<LightDesc> = description.nodes.mapNotNull { node -> node.light?.let(description.lights::getOrNull) }
    private val castsShadows: Boolean = sceneLights.any(::shouldCastShadows)
    private val look = timing.measure(LoadStage.LOOK) { SceneLook(stage, description.view, description.environment, castsShadows, folder, options) }
    private val materials = MaterialLibrary(
        stage.sceneEngine,
        folder,
        if (loadedCore.isPacked) PACKED_PARAMS_ROOT else PARAMS_ROOT,
        description.texture_uris,
        description.baked_texture_uris,
        description.baked_astc_texture_uris,
        decoder,
        selectCompileVariants(),
        compileScope,
        timing,
    )

    init {
        enableMotion()
    }

    private val geometry = GeometryFactory(engine, folder, options)
    private val transforms = engine.transformManager
    private val entities = EntityManager.get()
    private val geometryByDatablock = HashMap<String, DatablockGeometry?>()
    private val deformedNodeIndexes: Set<Int> = frame.deformers.map { deformer -> deformer.node }.toSet()
    private val deformedNodes = mutableListOf<DeformedNode>()
    private val meshNodes = mutableListOf<MeshNode>()
    private val lightNodes = mutableListOf<LightNode>()
    private val moduleSlots = ArrayList<ArrayList<ModuleInstances?>>()
    private val deferredTasks = LinkedHashSet<DeferredTask>()
    private val pendingMeshes = LinkedHashMap<Int, NodeDesc>()
    private val pendingLsystems = LinkedHashSet<GeneratedMesh>()
    private var isDeferring = false
    private var deferredStepCount = 0
    private var deferredCallCount = 0
    private var deferredNanos = 0L
    private var deferredMaxStepNanos = 0L
    private val generatedMeshes: List<GeneratedMesh> = frame.lsystems.mapIndexedNotNull { slot, info ->
        val id = info.lsystem?.let(description.lsystems::getOrNull)?.id ?: return@mapIndexedNotNull null
        val node = info.node ?: return@mapIndexedNotNull null
        GeneratedMesh(engine, scene, materials, options.skippedMaterials, castsShadows, id, node, slot)
    }
    private var routes = emptyArray<PropertyRoute>()
    private val lightTargets = HashMap<String, LightTarget>()
    private var lightUpdates = emptyList<LightTarget>()
    private val instanceSampler = TextureSampler(TextureSampler.MinFilter.NEAREST, TextureSampler.MagFilter.NEAREST, TextureSampler.WrapMode.CLAMP_TO_EDGE)
    private val matrix = FloatArray(MATRIX_SIZE)
    private val scalarValue = FloatArray(1)
    private val chunkRows = minOf(MAX_INSTANCE_ROWS, Texture.getMaxTextureSize(engine, Texture.Sampler.SAMPLER_2D))
    private var motionUniforms = FloatArray(0)
    private var nodeWorlds: FloatBuffer = FloatBuffer.allocate(0)
    private var visible = ByteArray(0)
    private val nodeChanged = BooleanArray(description.nodes.size)
    private val bench = RenderBench(folder.name) { stage.settings.debugLogs }

    val bindingSpecs: List<BindingSpec> = description.bindings.mapNotNull { binding -> binding.toBindingSpec() }

    suspend fun build() {
        try {
            yield()
            timing.measure(LoadStage.MATERIALS) { prewarmMaterials() }
            timing.measure(LoadStage.IMAGE_ARRAYS) { materials.preloadImageArrays(loadDispatcher) }
            timing.measure(LoadStage.GEOMETRY) { prepareGeometry() }
            yield()
            timing.measure(LoadStage.NODES) {
                description.nodes.forEachIndexed { index, node ->
                    yield()
                    when (node.kind) {
                        NodeKind.NODE_KIND_MESH -> if (isVisible(index)) buildMeshNode(index, node) else deferMeshNode(index, node)
                        NodeKind.NODE_KIND_LIGHT -> buildLightNode(index, node)
                        NodeKind.NODE_KIND_CAMERA, NodeKind.NODE_KIND_OTHER -> Unit
                    }
                }
            }
            deferHiddenLsystems()
            routes = description.property_pointers.map(::buildRoute).toTypedArray()
            lightUpdates = lightTargets.values.toList()
            yield()
            applyAperture(activeCamera?.aperture ?: DEFAULT_APERTURE)
            activeCamera?.let { lens -> stage.setLens(lens.yfov, lens.near, lens.far) }
            options.withPrefix("prop.").forEach { (key, raw) ->
                val id = key.substringBefore('.')
                val path = key.substringAfter('.')
                materials.setProperty(id, path, raw.split(",").mapNotNull(String::toFloatOrNull).toFloatArray())
            }
            isDeferring = true
            timing.measure(LoadStage.FIRST_APPLY) { applyFrame() }
            deferUnbuiltModules()
            isDeferring = deferredTasks.isNotEmpty()
            timing.measure(LoadStage.FINISH) {
                if (!isDeferring) geometry.finishPreparing()
                materials.finishLoading(hasDeferredWork = isDeferring)
            }
            if (options.debug) logNodes()
        } catch (t: Throwable) {
            close()
            throw t
        }
    }

    private fun logNodes() {
        meshNodes.forEach { m ->
            val at = if (readWorld(m.node)) matrix.slice(12..14) else emptyList()
            println("debug mesh ${description.nodes[m.node].name} visible=${isVisible(m.node)} inScene=${m.inScene} at=$at")
        }
        moduleSlots.forEachIndexed { generator, slots ->
            slots.forEachIndexed { slot, module -> module?.let { println("debug module $generator/$slot count=${it.count} chunks=${it.chunks?.size}") } }
        }
        println("debug renderables=${scene.renderableCount} lights=${scene.lightCount}")
    }

    fun setBinding(name: String, value: BindingValue) {
        val command = SceneCommands.binding(name, value)
        runCatching { core.command(command.encode()) }.onFailure { println("binding $name refused: ${it.message}") }
    }

    fun fire(name: String) {
        runCatching { core.command(SceneCommands.fire(name).encode()) }.onFailure { println("trigger $name refused: ${it.message}") }
    }

    fun restart() {
        val started = System.nanoTime()
        core.command(SceneCommands.reset().encode())
        frame = decode(core.frame())
        generatedMeshes.forEach(GeneratedMesh::invalidate)
        applyFrame()
        bench.reset(System.nanoTime() - started)
    }

    fun step(dt: Float) {
        val start = System.nanoTime()
        val view = core.tick(dt)
        val ticked = System.nanoTime()
        if (!view.changed && view.revision.toLong() == seenRevision + 1) {
            seenRevision = view.revision.toLong()
            bench.record(ticked - start, 0L, 0L, 0L)
            return
        }
        frame = decode(view)
        val decoded = System.nanoTime()
        applyFrame()
        bench.record(ticked - start, decoded - ticked, 0L, System.nanoTime() - decoded)
    }

    private fun loadCore(): LoadedCore {
        val packed = timing.measure(LoadStage.MANIFEST_READ) { folder.readOrNull(PACKED_MANIFEST) { readByteArray() } }
        val manifest = packed ?: timing.measure(LoadStage.MANIFEST_READ) { folder.bytes(SOURCE_MANIFEST) }
        return LoadedCore(timing.measure(LoadStage.RUST_LOAD) { SkCore.loadBytes(manifest, false) }, isPacked = packed != null)
    }

    private fun decode(view: FrameView): Frame {
        val revision = view.revision.toLong()
        if (revision != seenRevision + 1) isFullApplyPending = true
        seenRevision = revision
        val address = view.dataAddress.toLong()
        if (address != dataAddress || view.dataLength.toInt() != data.capacity()) {
            data = Pointer(address).getByteBuffer(0, view.dataLength.toLong())
            dataAddress = address
        }
        message.clear()
        message.write(Pointer(view.messageAddress.toLong()).getByteBuffer(0, view.messageLength.toLong()))
        return Frame.ADAPTER.decode(message)
    }

    private fun Span?.floats(): FloatBuffer {
        if (this == null) return FloatBuffer.allocate(0)
        return data.region(offset, length).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer()
    }

    private fun applyProperties() {
        frame.properties.forEach { property ->
            when (val route = routes[property.index]) {
                PropertyRoute.Ignored -> Unit
                PropertyRoute.Saturation -> property.findFirstComponent()?.let(look::setSaturation)
                PropertyRoute.CameraFov -> property.findFirstComponent()?.let(::updateFov)
                is PropertyRoute.Light -> property.findFirstComponent()?.let { value -> route.target.update(route.field, value) }
                is PropertyRoute.MaterialOverride -> applyMaterialOverride(route, property)
            }
        }
        lightUpdates.forEach(::applyLightUpdate)
    }

    private fun buildRoute(pointer: String): PropertyRoute {
        val parts = pointer.trim('/').split('/')
        val kind = parts.first()
        if (kind == "render_settings") {
            val isSaturation = parts.drop(1).joinToString("/") == "tone_mapping/saturation"
            return if (isSaturation) PropertyRoute.Saturation else PropertyRoute.Ignored
        }
        val id = parts.getOrNull(1) ?: return PropertyRoute.Ignored
        val path = parts.drop(2).joinToString("/")
        return when (kind) {
            "materialOverrides" -> materials.findUniform(id, path)?.let(PropertyRoute::MaterialOverride) ?: PropertyRoute.Ignored
            "lights" -> buildLightRoute(id, path)
            "cameras" -> if (path == "yfov" && id == activeCamera?.id) PropertyRoute.CameraFov else PropertyRoute.Ignored
            else -> PropertyRoute.Ignored
        }
    }

    private fun buildLightRoute(id: String, path: String): PropertyRoute {
        val field = when (path) {
            "intensity" -> LightField.INTENSITY
            "innerConeAngle" -> LightField.INNER_CONE
            "outerConeAngle" -> LightField.OUTER_CONE
            else -> return PropertyRoute.Ignored
        }
        val target = lightTargets.getOrPut(id) { LightTarget(lightNodes.filter { node -> node.light.id == id }, options.lightScale(id)) }
        return PropertyRoute.Light(target, field)
    }

    private fun Property.findFirstComponent(): Float? {
        val first = number ?: flag?.let { isSet -> if (isSet) 1.0 else 0.0 } ?: vector?.components?.firstOrNull()
        return first?.toFloat()
    }

    private fun applyMaterialOverride(route: PropertyRoute.MaterialOverride, property: Property) {
        val scalar = property.number ?: property.flag?.let { isSet -> if (isSet) 1.0 else 0.0 }
        if (scalar != null) {
            scalarValue[0] = scalar.toFloat()
            materials.setUniform(route.uniform, scalarValue)
            return
        }
        val components = property.vector?.components?.takeIf(List<Double>::isNotEmpty) ?: return
        materials.setUniform(route.uniform, FloatArray(components.size) { index -> components[index].toFloat() })
    }

    private fun updateFov(value: Float) {
        val lens = activeCamera ?: return
        stage.setLens(value, lens.near, lens.far)
    }

    private fun applyLightUpdate(target: LightTarget) {
        val hasUpdate = target.intensity != null || target.inner != null || target.outer != null
        if (!hasUpdate) return
        val lights = engine.lightManager
        target.nodes.forEach { node ->
            val instance = lights.getInstance(node.entity)
            target.intensity?.let { value ->
                val scaled = value * target.scale
                if (scaled != node.intensity) {
                    node.intensity = scaled
                    setIntensity(instance, lights.getType(instance), scaled)
                }
            }
            val inner = target.inner ?: node.innerCone
            val outer = target.outer ?: node.outerCone
            if ((target.inner != null || target.outer != null) && (inner != node.innerCone || outer != node.outerCone)) {
                node.innerCone = inner
                node.outerCone = outer
                setCone(node, instance)
            }
        }
        target.clearUpdate()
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
        frame.deformers.forEach { state ->
            val node = deformedNodes.firstOrNull { deformed -> deformed.node == state.node } ?: return@forEach
            applyDeformer(state.revision, node)
        }
    }

    private fun applyDeformer(revision: Long, node: DeformedNode) {
        if (revision == node.revision) return
        node.revision = revision
        node.parts.forEach { part ->
            val data = part.data
            val sent = data.positions.littleEndianBytes()
            val sentNormals = (data.normals ?: FloatArray(0)).littleEndianBytes()
            val bent = core.deformMesh(node.uid, sent, sentNormals)
            geometry.reshape(part, bent.positions.littleEndianFloats(), bent.normals.littleEndianFloats().takeIf { it.isNotEmpty() })
        }
    }

    private fun geometryFor(block: DatablockDesc): DatablockGeometry? = geometryByDatablock.getOrPut(block.uid) { geometry.build(block) }

    private fun findDatablock(node: NodeDesc): DatablockDesc? = node.datablock?.let(description.datablocks::getOrNull)

    private suspend fun prepareGeometry() {
        val meshBlocks = description.nodes.filter(::isDrawnMesh).mapNotNull(::findDatablock)
        val moduleBlocks = frame.generators
            .flatMap { generator -> generator.modules }
            .filter { module -> module.count > 0 }
            .mapNotNull { module -> module.datablock?.let(description.datablocks::getOrNull) }
        geometry.prepare((meshBlocks + moduleBlocks).distinctBy { block -> block.uid }, loadDispatcher)
    }

    private fun buildMeshNode(index: Int, node: NodeDesc) {
        if (node.cloner_source && !options.drawClonerSources) return
        val block = findDatablock(node) ?: return
        val built = if (index in deformedNodeIndexes) {
            geometry.build(block)?.also { deformedNodes += DeformedNode(index, node.uid, it.parts) }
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
        setWorld(entity, index)
        meshNodes += MeshNode(index, entity)
        frame.deformers.firstOrNull { state -> state.node == index }?.let { state ->
            deformedNodes.firstOrNull { deformed -> deformed.node == index }?.let { deformed -> applyDeformer(state.revision, deformed) }
        }
    }

    private fun deferMeshNode(index: Int, node: NodeDesc) {
        if (!isDrawnMesh(node)) return
        val block = findDatablock(node) ?: return
        val kind = if (block.procedural != null) MeshKind.GENERATED else MeshKind.IMPORTED
        pendingMeshes[index] = node
        findMaterialIds(block).forEach { id ->
            deferredTasks += DeferredTask.WarmMaterial(id, kind)
            deferredTasks += DeferredTask.WarmImages(id)
        }
        deferredTasks += DeferredTask.BuildMesh(index)
    }

    private fun buildVisiblePendingMeshes() {
        if (pendingMeshes.isEmpty()) return
        val shown = pendingMeshes.keys.filter(::isVisible)
        shown.forEach { index -> pendingMeshes.remove(index)?.let { node -> buildMeshNode(index, node) } }
    }

    private fun deferHiddenLsystems() {
        generatedMeshes.forEach { mesh ->
            if (isVisible(mesh.node)) return@forEach
            pendingLsystems += mesh
            frame.lsystems.getOrNull(mesh.slot)?.lsystem?.let(description.lsystems::getOrNull)?.let { recipe -> deferredTasks += DeferredTask.WarmLsystem(recipe) }
            deferredTasks += DeferredTask.BuildLsystem(mesh)
        }
    }

    private fun deferUnbuiltModules() {
        frame.generators.forEachIndexed { generator, state ->
            val isShown = state.node?.let(::isVisible) == true
            state.modules.forEachIndexed { slot, module ->
                val block = module.datablock?.let(description.datablocks::getOrNull)
                if (block != null && !(isShown && module.count > 0)) {
                    findMaterialIds(block).forEach { id ->
                        deferredTasks += DeferredTask.WarmMaterial(id, selectModuleKind(module))
                        deferredTasks += DeferredTask.WarmImages(id)
                    }
                }
                val built = moduleSlots.getOrNull(generator)?.getOrNull(slot)
                if (built != null && built.chunks == null) deferredTasks += DeferredTask.BuildModule(generator, slot)
            }
        }
    }

    val hasDeferredWork: Boolean get() = isDeferring

    fun buildDeferred(budgetNanos: Long) {
        if (!isDeferring) return
        val deadline = System.nanoTime() + budgetNanos
        deferredCallCount++
        do {
            val task = deferredTasks.first()
            deferredTasks.remove(task)
            val started = System.nanoTime()
            runDeferred(task)
            val spent = System.nanoTime() - started
            deferredStepCount++
            deferredNanos += spent
            deferredMaxStepNanos = maxOf(deferredMaxStepNanos, spent)
        } while (deferredTasks.isNotEmpty() && System.nanoTime() < deadline)
        engine.flush()
        if (deferredTasks.isEmpty()) finishDeferred()
    }

    private fun runDeferred(task: DeferredTask) {
        when (task) {
            is DeferredTask.WarmMaterial -> materials.prepare(task.id, task.kind, Material.CompilerPriorityQueue.LOW)
            is DeferredTask.WarmImages -> materials.buildImageArrays(task.id)
            is DeferredTask.WarmLsystem -> prepareLsystemMaterials(task.recipe, Material.CompilerPriorityQueue.LOW)
            is DeferredTask.BuildMesh -> pendingMeshes.remove(task.node)?.let { node -> buildMeshNode(task.node, node) }
            is DeferredTask.BuildModule -> buildDeferredModule(task)
            is DeferredTask.BuildLsystem -> if (pendingLsystems.remove(task.mesh)) applyGeneratedMesh(task.mesh, true)
        }
    }

    private fun buildDeferredModule(task: DeferredTask.BuildModule) {
        val module = moduleSlots.getOrNull(task.generator)?.getOrNull(task.slot) ?: return
        val node = frame.generators.getOrNull(task.generator)?.node ?: return
        if (module.chunks == null) buildModuleChunks(module, node)
    }

    private fun finishDeferred() {
        isDeferring = false
        geometry.finishPreparing()
        materials.finishDeferredLoading()
        println(
            "SceneKitDeferred scene=${folder.name} steps=$deferredStepCount calls=$deferredCallCount " +
                "total=${formatNanosAsMillis(deferredNanos)}ms maxStep=${formatNanosAsMillis(deferredMaxStepNanos)}ms",
        )
    }

    private fun readVisibility(): Boolean {
        val flags = frame.node_visible
        if (visible.size == flags.size && flags.rangeEquals(0, visible, 0, flags.size)) return false
        if (visible.size != flags.size) visible = ByteArray(flags.size)
        flags.copyInto(0, visible, 0, flags.size)
        return true
    }

    private fun prewarmMaterials() {
        readVisibility()
        prepareFirstFrameMaterials()
        engine.flush()
    }

    private fun prepareFirstFrameMaterials() {
        val priority = Material.CompilerPriorityQueue.HIGH
        description.nodes.forEachIndexed { index, node ->
            val block = findDatablock(node)
            if (block == null || !isDrawnMesh(node) || !isVisible(index)) return@forEachIndexed
            val kind = if (block.procedural != null) MeshKind.GENERATED else MeshKind.IMPORTED
            findMaterialIds(block).forEach { id -> materials.prepare(id, kind, priority) }
        }
        frame.generators.forEach { generator ->
            val isShown = generator.node?.let(::isVisible) == true
            generator.modules.forEach { module ->
                val block = module.datablock?.let(description.datablocks::getOrNull)
                if (block == null || !isShown || module.count <= 0) return@forEach
                findMaterialIds(block).forEach { id -> materials.prepare(id, selectModuleKind(module), priority) }
            }
        }
        frame.lsystems.forEach { lsystem ->
            val recipe = lsystem.lsystem?.let(description.lsystems::getOrNull)
            if (recipe == null || lsystem.node?.let(::isVisible) != true) return@forEach
            prepareLsystemMaterials(recipe, priority)
        }
    }

    private fun prepareLsystemMaterials(recipe: LSystemDesc, priority: Material.CompilerPriorityQueue) {
        recipe.trunk_material?.takeIf { id -> id !in options.skippedMaterials }?.let { id ->
            val kind = if (materials.hasFlow(id)) MeshKind.FLOW else MeshKind.GENERATED
            materials.prepare(id, kind, priority)
        }
        recipe.pen_materials
            .filter { id -> id !in options.skippedMaterials }
            .forEach { id -> materials.prepare(id, MeshKind.GENERATED, priority) }
    }

    private fun isDrawnMesh(node: NodeDesc): Boolean {
        val isHiddenSource = node.cloner_source && !options.drawClonerSources
        return node.kind == NodeKind.NODE_KIND_MESH && !isHiddenSource
    }

    private fun findMaterialIds(block: DatablockDesc): List<String> {
        val procedural = block.procedural
        val ids = if (procedural != null) listOfNotNull(procedural.material) else block.primitives?.primitives.orEmpty().mapNotNull { primitive -> primitive.material }
        return ids.filter { id -> id !in options.skippedMaterials }
    }

    private fun selectCompileVariants(): CompileVariants {
        val view = stage.view
        val firstVisible = frame.node_visible.toByteArray()
        val firstLights = description.nodes.withIndex()
            .filter { node -> isVisibleIn(firstVisible, node.index) }
            .mapNotNull { node -> node.value.light?.let(description.lights::getOrNull) }
        val lighting = selectLightingVariants(sceneLights)
        val receivesShadows = view.isShadowingEnabled && castsShadows
        val hasSsr = view.screenSpaceReflectionsOptions.enabled
        val variants = listOfNotNull(
            Material.UserVariantFilterBit.SHADOW_RECEIVER.takeIf { receivesShadows },
            Material.UserVariantFilterBit.VSM.takeIf { receivesShadows && view.shadowType == View.ShadowType.VSM },
            Material.UserVariantFilterBit.FOG.takeIf { view.fogOptions.enabled },
            Material.UserVariantFilterBit.SSR.takeIf { hasSsr },
        )
        val hasAmbientOcclusion = view.ambientOcclusionOptions.enabled
        val hasMotionVectors = view.temporalAntiAliasingOptions.enabled
        val hasDepthPass = receivesShadows || hasAmbientOcclusion || hasMotionVectors
        val scene = variants.fold(lighting, Int::or)
        val firstLighting = selectLightingVariants(firstLights)
        val laterLighting = lighting and firstLighting.inv()
        val fog = if (view.fogOptions.enabled) Material.UserVariantFilterBit.FOG else 0
        val depthVariants = Material.UserVariantFilterBit.VSM or Material.UserVariantFilterBit.SSR
        return CompileVariants(
            scene = scene,
            firstFrame = scene and laterLighting.inv(),
            firstFrameConstants = firstLighting or fog,
            firstFrameDepth = (scene and depthVariants).takeIf { hasDepthPass || hasSsr },
        )
    }

    private fun selectLightingVariants(lights: List<LightDesc>): Int {
        val directionalCount = lights.count { light -> selectLightType(light) == LightManager.Type.DIRECTIONAL }
        val hasPositionalLights = lights.size > directionalCount
        val variants = listOfNotNull(
            Material.UserVariantFilterBit.DIRECTIONAL_LIGHTING.takeIf { directionalCount > 0 },
            Material.UserVariantFilterBit.DYNAMIC_LIGHTING.takeIf { hasPositionalLights },
        )
        return variants.fold(0, Int::or)
    }

    private fun selectLightType(light: LightDesc): LightManager.Type = when (light.light_type) {
        LightType.LIGHT_TYPE_POINT -> LightManager.Type.POINT
        LightType.LIGHT_TYPE_SPOT -> LightManager.Type.SPOT
        LightType.LIGHT_TYPE_DIRECTIONAL -> LightManager.Type.DIRECTIONAL
    }

    private fun shouldCastShadows(light: LightDesc): Boolean {
        val override = options.number("lightshadow.${light.id}")
        if (override != null) return override > 0f
        return light.cast_shadows
    }

    private fun buildLightNode(index: Int, node: NodeDesc) {
        val light = node.light?.let(description.lights::getOrNull) ?: return
        val type = selectLightType(light)
        val entity = entities.create()
        transforms.create(entity)
        val lights = engine.lightManager
        LightManager.Builder(type).direction(0f, 0f, -1f).castShadows(shouldCastShadows(light)).build(engine, entity)
        val instance = lights.getInstance(entity)
        val color = light.color
        lights.setColor(instance, color?.r ?: 1f, color?.g ?: 1f, color?.b ?: 1f)
        if (type == LightManager.Type.SPOT) lights.setSpotLightCone(instance, light.inner_cone, light.outer_cone)
        val intensity = light.intensity * options.lightScale(light.id)
        setIntensity(instance, type, intensity)
        (options.number("lightrange.${light.id}") ?: light.range.takeIf { it > 0f })?.let { lights.setFalloff(instance, it) }
        if (options.debug) println("debug light ${light.id} type=$type set=$intensity get=${lights.getIntensity(instance)} cone=${light.inner_cone}/${light.outer_cone}")
        lightNodes += LightNode(index, entity, light, intensity)
    }

    private fun renderable(drawables: List<Drawable>, instances: Int?): Int {
        val entity = entities.create()
        transforms.create(entity)
        val shadows = castsShadows && drawables.none { materials.blending(it.materialId) == "add" }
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

    private fun buildModuleChunks(module: ModuleInstances, node: Int): List<ModuleChunk> {
        val chunks = buildChunks(module.datablock, module.count, module.motionWidth)
        if (chunks.isEmpty()) println("generator module datablock=${module.datablock} count=${module.count} has nothing to draw")
        module.chunks = chunks
        module.tableRevision = UNSET_REVISION
        chunks.forEach { chunk -> setWorld(chunk.entity, node) }
        return chunks
    }

    private fun buildChunks(datablock: Int?, count: Int, motionWidth: Int): List<ModuleChunk> {
        val kind = if (motionWidth > 0) MeshKind.MOTION else MeshKind.INSTANCED
        val block = datablock?.let(description.datablocks::getOrNull) ?: return emptyList()
        val geo = geometryFor(block) ?: return emptyList()
        return (0 until count step chunkRows).mapNotNull { start ->
            val rows = minOf(chunkRows, count - start)
            val texture = if (motionWidth > 0) materials.createInstanceTexture(rows, motionWidth) else materials.createInstanceTexture(rows)
            val drawables = geo.parts.mapNotNull { part ->
                val id = part.materialId?.takeIf { it !in options.skippedMaterials } ?: return@mapNotNull null
                materials.instantiate(id, kind, texture, instanceSampler)?.let { Drawable(part, id, it) }
            }
            if (drawables.isEmpty()) {
                materials.releaseTexture(texture)
                return@mapNotNull null
            }
            ModuleChunk(renderable(drawables, rows), rows, texture, drawables)
        }
    }

    private fun destroyModule(module: ModuleInstances) {
        module.chunks.orEmpty().forEach { chunk ->
            scene.remove(chunk.entity)
            engine.destroyEntity(chunk.entity)
            entities.destroy(chunk.entity)
            chunk.drawables.forEach { materials.release(it.materialId, it.instance) }
            materials.releaseTexture(chunk.texture)
        }
    }

    private fun applyFrame() {
        val isFull = isFullApplyPending
        isFullApplyPending = false
        applyProperties()
        applyDeformers()
        nodeWorlds = frame.node_worlds.floats()
        markChangedNodes(isFull)
        val isVisibilityPass = readVisibility() || isFull
        if (isVisibilityPass) buildVisiblePendingMeshes()
        meshNodes.forEach { m ->
            if (nodeChanged[m.node]) setWorld(m.entity, m.node)
            if (isVisibilityPass) m.inScene = toggle(m.entity, m.inScene, isVisible(m.node))
        }
        lightNodes.forEach { l ->
            if (nodeChanged[l.node]) setWorld(l.entity, l.node)
            if (isVisibilityPass) l.inScene = toggle(l.entity, l.inScene, isVisible(l.node))
        }
        if (cameraNode >= 0 && nodeChanged.getOrElse(cameraNode) { false } && readWorld(cameraNode)) camera.setModelMatrix(matrix)
        applyGenerators(isVisibilityPass)
        generatedMeshes.forEach { mesh ->
            if (mesh in pendingLsystems && !isVisible(mesh.node)) return@forEach
            pendingLsystems.remove(mesh)
            applyGeneratedMesh(mesh, isVisibilityPass)
        }
        stage.markStale()
    }

    private fun markChangedNodes(isFull: Boolean) {
        nodeChanged.fill(isFull)
        frame.changed_nodes.forEach { node -> if (node < nodeChanged.size) nodeChanged[node] = true }
    }

    private fun applyGenerators(isVisibilityPass: Boolean) {
        frame.generators.forEachIndexed { index, generator ->
            if (index == moduleSlots.size) moduleSlots += ArrayList<ModuleInstances?>()
            val slots = moduleSlots[index]
            generator.modules.forEachIndexed { slot, module ->
                if (slot == slots.size) slots += null
                slots[slot] = updateModule(generator, module, slots[slot], isVisibilityPass)
            }
            while (slots.size > generator.modules.size) slots.removeAt(slots.lastIndex)?.let(::destroyModule)
        }
        while (moduleSlots.size > frame.generators.size) moduleSlots.removeAt(moduleSlots.lastIndex).forEach { module -> module?.let(::destroyModule) }
    }

    private fun applyGeneratedMesh(mesh: GeneratedMesh, isVisibilityPass: Boolean) {
        val state = frame.lsystems.getOrNull(mesh.slot)
        val isReshaped = (state?.epoch ?: 0L).toULong() != mesh.epoch
        if (isReshaped) {
            core.lsystemGeometry(mesh.id)?.let { view -> mesh.update(view, Pointer(view.address.toLong()).getByteBuffer(0, view.length.toLong())) }
        }
        mesh.pulses(state?.pulses, state?.pulses_revision ?: 0L, data)
        val isPlaced = isReshaped || isVisibilityPass || nodeChanged.getOrElse(mesh.node) { false }
        if (isPlaced && readWorld(mesh.node)) mesh.place(matrix, isVisible(mesh.node))
    }

    private fun updateModule(generator: GeneratorFrame, module: ModuleFrame, existing: ModuleInstances?, isVisibilityPass: Boolean): ModuleInstances? {
        val count = module.count
        val node = generator.node
        val motionWidth = module.motion?.width ?: 0
        val reused = existing?.takeIf { current -> current.count == count && current.datablock == module.datablock && current.motionWidth == motionWidth }
        if (reused == null) existing?.let(::destroyModule)
        if (count == 0 || node == null) return null
        val target = reused ?: ModuleInstances(count, module.datablock, motionWidth)
        val isNew = reused == null
        val isMoved = isNew || nodeChanged.getOrElse(node) { false }
        val wasCollapsed = target.isCollapsed
        if (isMoved) target.isCollapsed = isCollapsed(node)
        val isToggled = isNew || isVisibilityPass || wasCollapsed != target.isCollapsed
        val show = isVisible(node) && !target.isCollapsed
        val isBuilt = target.chunks != null
        val chunks = target.chunks ?: if (show || !isDeferring) buildModuleChunks(target, node) else emptyList()
        if (show && target.revision != module.revision) {
            val motion = module.motion
            if (motion != null) uploadMotion(target, motion) else uploadModule(target, module.transforms)
            target.revision = module.revision
        }
        chunks.forEach { chunk ->
            if (isMoved && isBuilt) setWorld(chunk.entity, node)
            if (isToggled) chunk.inScene = toggle(chunk.entity, chunk.inScene, show)
        }
        return target
    }

    private fun selectModuleKind(module: ModuleFrame): MeshKind = if (module.motion != null) MeshKind.MOTION else MeshKind.INSTANCED

    private fun enableMotion() {
        val datablocks = description.datablocks.indices.filter { index -> isMotionReady(description.datablocks[index]) }
        if (datablocks.isEmpty()) return
        core.command(SceneCommands.motion(datablocks).encode())
        frame = decode(core.frame())
    }

    private fun isMotionReady(block: DatablockDesc): Boolean {
        val ids = findMaterialIds(block)
        return ids.isNotEmpty() && ids.all(materials::hasMotion)
    }

    private fun uploadMotion(module: ModuleInstances, motion: MotionFrame) {
        val table = motion.table
        if (table != null && module.tableRevision != motion.table_revision) {
            uploadMotionTable(module, table, motion.width)
            module.tableRevision = motion.table_revision
        }
        val uniforms = motion.uniforms ?: return
        val floats = uniforms.length / Float.SIZE_BYTES
        if (motionUniforms.size != floats) motionUniforms = FloatArray(floats)
        data.region(uniforms.offset, uniforms.length).order(ByteOrder.LITTLE_ENDIAN).asFloatBuffer().get(motionUniforms)
        module.chunks.orEmpty().forEach { chunk ->
            chunk.drawables.forEach { drawable -> materials.setMotionUniforms(drawable.instance, motionUniforms) }
        }
    }

    private fun uploadMotionTable(module: ModuleInstances, table: Span, width: Int) {
        var offset = table.offset
        val end = table.offset + table.length
        module.chunks.orEmpty().forEach { chunk ->
            val length = chunk.rows * width * TEXEL_BYTES
            if (offset + length > end) return
            materials.uploadInstances(chunk.texture, data.region(offset, length))
            bench.uploads++
            bench.uploadBytes += length
            offset += length
        }
    }

    private fun uploadModule(module: ModuleInstances, transforms: Span?) {
        val span = transforms ?: return
        var offset = span.offset
        val end = span.offset + span.length
        module.chunks.orEmpty().forEach { chunk ->
            val length = chunk.rows * MATRIX_SIZE * Float.SIZE_BYTES
            if (offset + length > end) return
            uploadChunk(chunk, data.region(offset, length))
            offset += length
        }
    }

    private fun uploadChunk(chunk: ModuleChunk, rows: ByteBuffer) {
        val values = rows.duplicate().order(ByteOrder.nativeOrder()).asLongBuffer()
        val basis = chunk.basis
        if (basis != null && isBasisUnchanged(basis, values, chunk.rows)) {
            bench.uploadBytes += materials.uploadInstancePositions(chunk.texture, rows, chunk.rows)
            bench.uploads++
            return
        }
        materials.uploadInstances(chunk.texture, rows)
        bench.uploads++
        bench.uploadBytes += rows.remaining()
        when {
            basis != null -> {
                chunk.basis = null
                chunk.basisRetryIn = BASIS_RETRY_FRAMES
            }
            chunk.basisRetryIn > 0 -> chunk.basisRetryIn--
            else -> chunk.basis = copyBasis(values, chunk.rows)
        }
    }

    private fun isBasisUnchanged(basis: LongArray, values: LongBuffer, rows: Int): Boolean {
        for (row in 0 until rows) {
            val source = row * ROW_LONGS
            val kept = row * BASIS_LONGS
            for (index in 0 until BASIS_LONGS) {
                if (values.get(source + index) != basis[kept + index]) return false
            }
        }
        return true
    }

    private fun copyBasis(values: LongBuffer, rows: Int): LongArray {
        val basis = LongArray(rows * BASIS_LONGS)
        for (row in 0 until rows) {
            for (index in 0 until BASIS_LONGS) basis[row * BASIS_LONGS + index] = values.get(row * ROW_LONGS + index)
        }
        return basis
    }

    private fun isVisible(node: Int): Boolean = isVisibleIn(visible, node)

    private fun isCollapsed(node: Int): Boolean {
        if (!readWorld(node)) return false
        return (0 until BASIS_COLUMNS).all { column -> columnLengthSquared(column) == 0f }
    }

    private fun columnLengthSquared(column: Int): Float {
        val start = column * BASIS_COLUMNS_STRIDE
        return matrix[start] * matrix[start] + matrix[start + 1] * matrix[start + 1] + matrix[start + 2] * matrix[start + 2]
    }

    private fun isVisibleIn(flags: ByteArray, node: Int): Boolean = node < flags.size && flags[node].toInt() != 0

    private fun toggle(entity: Int, current: Boolean, show: Boolean): Boolean {
        if (show == current) return current
        if (show) scene.addEntity(entity) else scene.remove(entity)
        return show
    }

    private fun readWorld(node: Int): Boolean {
        val worlds = nodeWorlds
        if (node < 0 || (node + 1) * MATRIX_SIZE > worlds.limit()) return false
        worlds.position(node * MATRIX_SIZE)
        worlds.get(matrix)
        return true
    }

    private fun setWorld(entity: Int, node: Int) {
        if (!readWorld(node)) return
        transforms.setTransform(transforms.getInstance(entity), matrix)
        bench.transforms++
    }

    private fun applyAperture(fNumber: Float) {
        val n = fNumber.coerceIn(MIN_APERTURE, MAX_APERTURE)
        val scale = (n * n) / (DEFAULT_APERTURE * DEFAULT_APERTURE)
        val shutter = (DEFAULT_SHUTTER * scale).coerceIn(MIN_SHUTTER, MAX_SHUTTER)
        camera.setExposure(n, shutter, DEFAULT_ISO * DEFAULT_SHUTTER * scale / shutter)
    }

    override fun close() {
        engine.flushAndWait()
        moduleSlots.forEach { slots -> slots.forEach { module -> module?.let(::destroyModule) } }
        moduleSlots.clear()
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
    }
}
