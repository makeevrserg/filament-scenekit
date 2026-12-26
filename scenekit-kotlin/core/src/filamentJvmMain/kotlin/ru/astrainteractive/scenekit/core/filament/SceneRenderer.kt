package ru.astrainteractive.scenekit.core.filament

import com.sun.jna.Pointer
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.yield
import okio.Buffer
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.image.api.ImageDecoder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.buildBindingCommand
import ru.astrainteractive.scenekit.core.manifest.util.buildFireCommand
import ru.astrainteractive.scenekit.core.manifest.util.buildResetCommand
import ru.astrainteractive.scenekit.core.manifest.util.filterByPrefix
import ru.astrainteractive.scenekit.core.manifest.util.isDebug
import ru.astrainteractive.scenekit.core.manifest.util.skippedMaterials
import ru.astrainteractive.scenekit.core.manifest.util.toBindingSpec
import ru.astrainteractive.scenekit.core.model.BindingSpec
import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.core.model.SceneCommandError
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.memory.RenderBench
import ru.astrainteractive.scenekit.core.pacing.model.LoadStage
import ru.astrainteractive.scenekit.core.util.buildCompileVariants
import ru.astrainteractive.scenekit.core.util.shouldCastShadows
import sceneapi.v1.BindingDesc
import sceneapi.v1.CameraDesc
import sceneapi.v1.DatablockDesc
import sceneapi.v1.DeformerState
import sceneapi.v1.Frame
import sceneapi.v1.GeneratorFrame
import sceneapi.v1.LightDesc
import sceneapi.v1.NodeKind
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.FrameView
import uniffi.sk_ffi.SkCore
import java.nio.ByteBuffer
import kotlin.time.Duration
import kotlin.time.TimeSource

internal class SceneRenderer(
    private val stage: SceneStage,
    private val folder: SceneFolder,
    loadedCore: LoadedCore,
    decoder: ImageDecoder,
    compileScope: CoroutineScope,
    private val loadDispatcher: CoroutineDispatcher,
    private val timing: LoadTiming,
    private val options: RenderOptions,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val engine = stage.engine
    private val scene = stage.scene
    private val camera = stage.camera
    private val message = Buffer()
    private var data: ByteBuffer = ByteBuffer.allocate(0)
    private var dataAddress = 0L
    private var seenRevision = 0L
    private var isFullApplyPending = true
    private val bench = RenderBench(folder.name, logger)
    private val core: SkCore = loadedCore.core
    private val description: SceneDescription = loadedCore.description
    private val cameraNode: Int = description.camera_node ?: -1
    private val activeCamera: CameraDesc? = description.nodes
        .getOrNull(cameraNode)
        ?.camera
        ?.let(description.cameras::getOrNull)
    private var frame: Frame = timing.measure(LoadStage.FIRST_FRAME) { decodeFrame(core.frame()) }
    private val sceneLights: List<LightDesc> = description.nodes.mapNotNull { node ->
        node.light?.let(description.lights::getOrNull)
    }
    private val castsShadows: Boolean = sceneLights.any { light -> light.shouldCastShadows(options) }
    private val hasRefraction: Boolean = loadedCore.preloadedMaterials.values.any { state ->
        state?.params?.uniforms?.any { uniform -> uniform.name == TRANSMISSION_UNIFORM } == true
    }
    private val nodeState = SceneNodeState(
        engine = engine,
        scene = scene,
        bench = bench,
        nodeCount = description.nodes.size,
    )
    private val look = SceneLook(
        stage = stage,
        viewDesc = description.view,
        environment = description.environment,
        castsShadows = castsShadows,
        hasRefraction = hasRefraction,
        folder = folder,
        preloadedEnvironment = loadedCore.preloadedEnvironment,
        options = options,
        logger = logger,
    )
    private val materials: MaterialLibrary = MaterialLibrary(
        engine = engine,
        catalog = MaterialCatalog(
            sceneEngine = stage.sceneEngine,
            folder = folder,
            paramsRoot = if (loadedCore.isPacked) PACKED_PARAMS_ROOT else PARAMS_ROOT,
            preloadedStates = loadedCore.preloadedMaterials,
            textureStore = MaterialTextureStore(
                sceneEngine = stage.sceneEngine,
                folder = folder,
                textureUris = description.texture_uris,
                bakedTextureUris = description.baked_texture_uris,
                bakedAstcTextureUris = description.baked_astc_texture_uris,
                decoder = decoder,
                logger = logger,
            ),
            compileTracker = MaterialCompileTracker(
                engine = engine,
                view = stage.view,
                compileVariants = buildCompileVariants(
                    view = stage.view,
                    description = description,
                    frame = frame,
                    sceneLights = sceneLights,
                    castsShadows = castsShadows,
                ),
                compileScope = compileScope,
                timing = timing,
            ),
            logger = logger,
        ),
        instanceUploader = InstanceTextureUploader(engine),
        logger = logger,
    )
    private val geometry = SceneGeometryStore(
        engine = engine,
        folder = folder,
        options = options,
        logger = logger,
    )
    private val meshBuilder = SceneMeshBuilder(
        engine = engine,
        scene = scene,
        core = core,
        description = description,
        materials = materials,
        geometry = geometry,
        nodeState = nodeState,
        options = options,
        castsShadows = castsShadows,
        deformedNodeIndexes = frame.deformers.map(DeformerState::node).toSet(),
        logger = logger,
    )
    private val moduleRenderer = SceneModuleRenderer(
        engine = engine,
        scene = scene,
        motionPasses = stage.motionPasses,
        description = description,
        materials = materials,
        meshBuilder = meshBuilder,
        nodeState = nodeState,
        options = options,
        bench = bench,
        logger = logger,
    )
    private val propertyRouter = ScenePropertyRouter(
        engine = engine,
        stage = stage,
        look = look,
        materials = materials,
        activeCamera = activeCamera,
        options = options,
    )
    private val deferredBuilder = SceneDeferredBuilder(
        engine = engine,
        folder = folder,
        description = description,
        materials = materials,
        geometry = geometry,
        meshBuilder = meshBuilder,
        moduleRenderer = moduleRenderer,
        nodeState = nodeState,
        options = options,
        logger = logger,
    )
    private val generatedMeshes: List<GeneratedMesh> = frame.lsystems.mapIndexedNotNull { slot, info ->
        val id = info.lsystem?.let(description.lsystems::getOrNull)?.id ?: return@mapIndexedNotNull null
        val node = info.node ?: return@mapIndexedNotNull null
        GeneratedMesh(
            engine = engine,
            scene = scene,
            materials = materials,
            skipped = options.skippedMaterials,
            receivesShadows = castsShadows,
            id = id,
            node = node,
            slot = slot,
        )
    }

    val bindingSpecs: List<BindingSpec> = description.bindings.mapNotNull(BindingDesc::toBindingSpec)
    val hasDeferredWork: Boolean
        get() = deferredBuilder.isDeferring

    private fun decodeFrame(view: FrameView): Frame {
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

    private fun applyFrame() {
        val isFull = isFullApplyPending
        isFullApplyPending = false
        propertyRouter.applyProperties(frame.properties)
        meshBuilder.applyDeformers(frame.deformers)
        nodeState.updateNodeWorlds(data, frame.node_worlds)
        nodeState.markChangedNodes(frame.changed_nodes, isFull)
        val isVisibilityPass = nodeState.readVisibility(frame.node_visible) || isFull
        if (isVisibilityPass) deferredBuilder.buildVisiblePendingMeshes(frame)
        meshBuilder.meshNodes.forEach { mesh ->
            if (nodeState.nodeChanged[mesh.node]) nodeState.setWorld(mesh.entity, mesh.node)
            if (isVisibilityPass) {
                mesh.updateInScene(
                    nodeState.toggleEntity(
                        entity = mesh.entity,
                        isCurrentlyShown = mesh.isInScene,
                        shouldShow = nodeState.isVisible(mesh.node),
                    ),
                )
            }
        }
        meshBuilder.lightNodes.forEach { light ->
            if (nodeState.nodeChanged[light.node]) nodeState.setWorld(light.entity, light.node)
            if (isVisibilityPass) {
                light.updateInScene(
                    nodeState.toggleEntity(
                        entity = light.entity,
                        isCurrentlyShown = light.isInScene,
                        shouldShow = nodeState.isVisible(light.node),
                    ),
                )
            }
        }
        val hasCamera = cameraNode >= 0
        val hasCameraMoved = hasCamera && nodeState.nodeChanged.getOrElse(cameraNode) { false }
        if (hasCameraMoved && nodeState.readWorld(cameraNode)) stage.setCameraModel(nodeState.matrix)
        moduleRenderer.applyGenerators(
            generators = frame.generators,
            data = data,
            isVisibilityPass = isVisibilityPass,
            isDeferring = deferredBuilder.isDeferring,
        )
        generatedMeshes.forEach { mesh ->
            if (mesh in deferredBuilder.pendingLsystems && !nodeState.isVisible(mesh.node)) return@forEach
            deferredBuilder.pendingLsystems.remove(mesh)
            mesh.applyFrameState(
                state = frame.lsystems.getOrNull(mesh.slot),
                core = core,
                data = data,
                nodeState = nodeState,
                isVisibilityPass = isVisibilityPass,
            )
        }
        stage.setStale(true)
    }

    private fun configureCameraAndOverrides() {
        val aperture = (activeCamera?.aperture ?: DEFAULT_APERTURE).coerceIn(MIN_APERTURE, MAX_APERTURE)
        val scale = (aperture * aperture) / (DEFAULT_APERTURE * DEFAULT_APERTURE)
        val shutter = DEFAULT_SHUTTER.times(scale).coerceIn(MIN_SHUTTER, MAX_SHUTTER)
        camera.setExposure(
            aperture,
            shutter,
            DEFAULT_ISO * DEFAULT_SHUTTER * scale / shutter,
        )
        activeCamera?.let { lens ->
            stage.setLens(
                yfovRadians = lens.yfov,
                near = lens.near,
                far = lens.far,
            )
        }
        options.filterByPrefix("prop.").forEach { (key, raw) ->
            val id = key.substringBefore('.')
            val path = key.substringAfter('.')
            val values = raw.split(",").mapNotNull(String::toFloatOrNull).toFloatArray()
            materials.findUniform(id, path)?.let { uniform -> materials.setUniform(uniform, values) }
        }
    }

    suspend fun build() {
        try {
            yield()
            coroutineScope {
                val materialJob = launch {
                    timing.measure(LoadStage.MATERIALS) {
                        deferredBuilder.prewarmFirstFrameMaterials(frame, loadDispatcher)
                    }
                    timing.measure(LoadStage.LOOK) {
                        look.loadEnvironment()
                    }
                    timing.measure(LoadStage.IMAGE_ARRAYS) {
                        materials.catalog.preloadImageArrays(loadDispatcher)
                    }
                }
                val geometryJob = launch {
                    timing.measure(LoadStage.GEOMETRY) {
                        val meshBlocks = description.nodes
                            .filter(meshBuilder::isDrawnMesh)
                            .mapNotNull { node -> node.datablock?.let(description.datablocks::getOrNull) }
                        val moduleBlocks = frame.generators
                            .flatMap(GeneratorFrame::modules)
                            .filter { module -> module.count > 0 }
                            .mapNotNull { module -> module.datablock?.let(description.datablocks::getOrNull) }
                        geometry.prepare(meshBlocks.plus(moduleBlocks).distinctBy(DatablockDesc::uid), loadDispatcher)
                    }
                }
                materialJob.join()
                geometryJob.join()
            }
            yield()
            timing.measure(LoadStage.NODES) {
                description.nodes.forEachIndexed { index, node ->
                    yield()
                    when (node.kind) {
                        NodeKind.NODE_KIND_MESH -> {
                            if (nodeState.isVisible(index)) {
                                meshBuilder.buildMeshNode(
                                    index = index,
                                    node = node,
                                    deformers = frame.deformers,
                                )
                            } else {
                                deferredBuilder.deferMeshNode(index, node)
                            }
                        }
                        NodeKind.NODE_KIND_LIGHT -> meshBuilder.buildLightNode(index, node)
                        NodeKind.NODE_KIND_CAMERA, NodeKind.NODE_KIND_OTHER -> Unit
                    }
                }
            }
            deferredBuilder.enqueueHiddenLsystems(frame, generatedMeshes)
            propertyRouter.initializeRoutes(description.property_pointers, meshBuilder.lightNodes)
            yield()
            configureCameraAndOverrides()
            deferredBuilder.beginDeferredPhase()
            timing.measure(LoadStage.FIRST_APPLY) { applyFrame() }
            timing.measure(LoadStage.FINISH) { deferredBuilder.finalizeInitialQueue(frame) }
            if (options.isDebug) {
                logger.info(LOG_TAG, "debug renderables=${scene.renderableCount} lights=${scene.lightCount}")
            }
        } catch (t: Throwable) {
            close()
            throw t
        }
    }

    private fun sendCommand(encoded: ByteArray, what: String) {
        try {
            core.command(encoded)
        } catch (t: Throwable) {
            throw SceneCommandError("$what refused: ${t.message}", t)
        }
    }

    fun applyBinding(name: String, value: BindingValue) {
        sendCommand(buildBindingCommand(name, value).encode(), "binding $name")
    }

    fun setBinding(name: String, value: BindingValue) {
        runCatching { applyBinding(name, value) }.onFailure { t ->
            logger.warn(LOG_TAG, t.message.orEmpty(), t)
        }
    }

    fun setBindings(bindings: Map<String, BindingValue>) {
        if (bindings.isEmpty()) return
        val encoded = bindings.entries.map { (name, value) ->
            buildBindingCommand(name, value).encode()
        }
        runCatching { core.commands(encoded) }.onFailure { t ->
            val error = SceneCommandError("bindings ${bindings.keys.joinToString()} refused", t)
            logger.warn(LOG_TAG, error.message.orEmpty(), error)
        }
    }

    fun applyTrigger(name: String) {
        sendCommand(buildFireCommand(name).encode(), "trigger $name")
    }

    fun fire(name: String) {
        runCatching { applyTrigger(name) }.onFailure { t ->
            logger.warn(LOG_TAG, t.message.orEmpty(), t)
        }
    }

    private fun reapplyReplacedScene() {
        frame = decodeFrame(core.frame())
        generatedMeshes.forEach(GeneratedMesh::invalidate)
        applyFrame()
    }

    fun restart() {
        val started = TimeSource.Monotonic.markNow()
        core.command(buildResetCommand().encode())
        reapplyReplacedScene()
        bench.recordReset(started.elapsedNow())
    }

    fun selectSlot(slotId: String): Boolean {
        if (!core.selectSlot(slotId)) return false
        reapplyReplacedScene()
        return true
    }

    fun dropSlot(slotId: String): Boolean {
        if (!core.dropSlot(slotId)) return false
        reapplyReplacedScene()
        return true
    }

    fun step(dtSeconds: Float) {
        val isDebugLogs = stage.settings.debugLogs
        if (!isDebugLogs) {
            val view = core.tick(dtSeconds)
            if (!view.changed && view.revision.toLong() == seenRevision + 1) {
                seenRevision = view.revision.toLong()
                return
            }
            frame = decodeFrame(view)
            applyFrame()
            return
        }
        val start = TimeSource.Monotonic.markNow()
        val view = core.tick(dtSeconds)
        val tickDuration = start.elapsedNow()
        if (!view.changed && view.revision.toLong() == seenRevision + 1) {
            seenRevision = view.revision.toLong()
            bench.recordFrame(
                tick = tickDuration,
                receive = Duration.ZERO,
                compare = Duration.ZERO,
                apply = Duration.ZERO,
                isDebugLogs = true,
            )
            return
        }
        val decodeStart = TimeSource.Monotonic.markNow()
        frame = decodeFrame(view)
        val decodeDuration = decodeStart.elapsedNow()
        val applyStart = TimeSource.Monotonic.markNow()
        applyFrame()
        bench.recordFrame(
            tick = tickDuration,
            receive = decodeDuration,
            compare = Duration.ZERO,
            apply = applyStart.elapsedNow(),
            isDebugLogs = true,
        )
    }

    fun onFirstFramePresented() {
        materials.compileTracker.onFirstFramePresented()
    }

    fun buildDeferred(budget: Duration) {
        deferredBuilder.buildDeferred(
            budget = budget,
            frame = frame,
        ) { mesh ->
            mesh.applyFrameState(
                state = frame.lsystems.getOrNull(mesh.slot),
                core = core,
                data = data,
                nodeState = nodeState,
                isVisibilityPass = true,
            )
        }
    }

    override fun close() {
        engine.flush()
        moduleRenderer.close()
        generatedMeshes.forEach(GeneratedMesh::close)
        meshBuilder.close()
        look.close()
        geometry.close()
        materials.close()
        core.close()
        folder.releaseCache()
    }

    fun interface Factory {
        suspend operator fun invoke(
            stage: SceneStage,
            folder: SceneFolder,
            loadJob: Job,
            timing: LoadTiming,
            preloadedCore: PreloadedCoreHandle,
        ): SceneRenderer
    }

    private companion object {
        const val LOG_TAG = "SceneKitRenderer"
        const val DEFAULT_APERTURE = 16f
        const val DEFAULT_SHUTTER = 1f / 125f
        const val DEFAULT_ISO = 100f
        const val MIN_APERTURE = 0.5f
        const val MAX_APERTURE = 64f
        const val MIN_SHUTTER = 1f / 25000f
        const val MAX_SHUTTER = 60f
        const val PACKED_PARAMS_ROOT = "packed/materials"
        const val PARAMS_ROOT = "materials"
        const val TRANSMISSION_UNIFORM = "transmissionFactor"
    }
}
