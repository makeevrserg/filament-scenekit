package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.readBytes
import kotlinx.cinterop.toCPointer
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.util.buildCompileVariants
import ru.astrainteractive.scenekit.filamentapple.skf_engine_flush
import ru.astrainteractive.scenekit.filamentapple.skf_engine_flush_and_wait
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_camera_model
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_exposure
import sceneapi.v1.CameraDesc
import sceneapi.v1.Command
import sceneapi.v1.Frame
import sceneapi.v1.LightDesc
import sceneapi.v1.NodeDesc
import sceneapi.v1.NodeKind
import sceneapi.v1.Reset
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.FrameView
import uniffi.sk_ffi.SkCore
import uniffi.sk_ffi.SkException
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import kotlin.time.DurationUnit

internal class SceneRenderer(
    private val stage: SceneStage,
    folder: SceneFolder,
    loaded: LoadedCore,
    lookFactory: SceneLook.Factory,
    materialsFactory: MaterialLibrary.Factory,
    routerFactory: ScenePropertyRouter.Factory,
    nodeStateFactory: SceneNodeState.Factory,
    meshBuilderFactory: SceneMeshBuilder.Factory,
) {
    private val engine: CPointer<SKFEngine> = stage.engine
    private val core: SkCore = loaded.core
    private val description: SceneDescription = loaded.description
    private val cameraNode: Int = description.camera_node ?: -1
    private val activeCamera: CameraDesc? = description.nodes
        .getOrNull(cameraNode)
        ?.camera
        ?.let(description.cameras::getOrNull)
    private val nodeState: SceneNodeState = nodeStateFactory.invoke(
        engine = engine,
        stage = stage.stage,
        nodeCount = description.nodes.size,
    )
    private val look: SceneLook
    private val materials: MaterialLibrary
    private val router: ScenePropertyRouter
    private val meshBuilder: SceneMeshBuilder
    private var frame: Frame
    private var seenRevision: Long = 0
    private var isFullApplyPending: Boolean = true

    private fun decode(view: FrameView): Frame {
        if (view.revision.toLong() != seenRevision + 1) isFullApplyPending = true
        seenRevision = view.revision.toLong()
        nodeState.readData(view)
        val message = view.messageAddress.toLong().toCPointer<ByteVar>() ?: return Frame()
        return Frame.ADAPTER.decode(message.readBytes(view.messageLength.toInt()))
    }

    private fun applyFrame() {
        val isFull = isFullApplyPending
        isFullApplyPending = false
        router.apply(frame.properties)
        nodeState.markChangedNodes(frame.changed_nodes, isFull)
        val isVisibilityPass = nodeState.readVisibility(frame.node_visible) || isFull
        val worlds = frame.node_worlds
        val nodeChanged = nodeState.nodeChanged
        meshBuilder.meshNodes.forEach { mesh ->
            if (nodeChanged[mesh.node]) {
                nodeState.applyWorld(
                    worlds = worlds,
                    entity = mesh.entity,
                    node = mesh.node,
                )
            }
            if (!isVisibilityPass) return@forEach
            mesh.isInScene = nodeState.toggle(
                entity = mesh.entity,
                current = mesh.isInScene,
                show = nodeState.isVisible(mesh.node),
            )
        }
        meshBuilder.lightNodes.forEach { light ->
            if (nodeChanged[light.node]) {
                nodeState.applyWorld(
                    worlds = worlds,
                    entity = light.entity,
                    node = light.node,
                )
            }
            if (!isVisibilityPass) return@forEach
            light.isInScene = nodeState.toggle(
                entity = light.entity,
                current = light.isInScene,
                show = nodeState.isVisible(light.node),
            )
        }
        if (cameraNode in nodeChanged.indices && nodeChanged[cameraNode]) {
            nodeState.findWorld(worlds, cameraNode)?.let { matrix -> skf_stage_set_camera_model(stage.stage, matrix) }
        }
        stage.isStale = true
    }

    private fun build() {
        nodeState.readVisibility(frame.node_visible)
        meshBuilder.prepareFirstFrameMaterials()
        skf_engine_flush(engine)
        description.nodes.forEachIndexed { index, node ->
            when (node.kind) {
                NodeKind.NODE_KIND_MESH -> meshBuilder.buildMeshNode(
                    index = index,
                    node = node,
                    worlds = frame.node_worlds,
                )

                NodeKind.NODE_KIND_LIGHT -> meshBuilder.buildLightNode(index, node)
                else -> Unit
            }
        }
        meshBuilder.finishPreparing()
        router.buildRoutes(description.property_pointers, meshBuilder.lightNodes)
        val fNumber = activeCamera?.aperture ?: DEFAULT_APERTURE
        val aperture = fNumber.coerceIn(MINIMUM_APERTURE, MAXIMUM_APERTURE)
        val scale = (aperture * aperture) / (DEFAULT_APERTURE * DEFAULT_APERTURE)
        val scaledShutter = DEFAULT_SHUTTER * scale.toDouble()
        val shutter = scaledShutter.coerceIn(MINIMUM_SHUTTER, MAXIMUM_SHUTTER)
        skf_stage_set_exposure(
            stage.stage,
            aperture,
            shutter.toDouble(DurationUnit.SECONDS).toFloat(),
            DEFAULT_ISO * scaledShutter.div(shutter).toFloat(),
        )
        activeCamera?.let { lens ->
            stage.setLens(
                yfov = lens.yfov,
                near = lens.near,
                far = lens.far,
            )
        }
        applyFrame()
    }

    private fun logUnsupported() {
        val hasGenerators = frame.generators.isNotEmpty()
        val hasLsystems = frame.lsystems.isNotEmpty()
        val hasDeformers = frame.deformers.isNotEmpty()
        if (!hasGenerators && !hasLsystems && !hasDeformers) return
        val generators = "generators=${frame.generators.size}"
        val lsystems = "lsystems=${frame.lsystems.size}"
        val deformers = "deformers=${frame.deformers.size}"
        logScene("not rendered on Apple yet: $generators $lsystems $deformers")
    }

    fun step(step: Duration) {
        val view = core.tick(step.toDouble(DurationUnit.SECONDS).toFloat())
        val isPlain = !view.changed && view.revision.toLong() == seenRevision + 1
        if (isPlain) {
            nodeState.readData(view)
            seenRevision = view.revision.toLong()
            return
        }
        frame = decode(view)
        applyFrame()
    }

    fun restart() {
        val command = Command(reset = Reset())
        try {
            core.command(Command.ADAPTER.encode(command))
        } catch (t: SkException) {
            logScene("reset refused: ${t.message}")
            return
        }
        frame = decode(core.frame())
        applyFrame()
    }

    fun close() {
        skf_engine_flush_and_wait(engine)
        meshBuilder.close()
        materials.close()
        core.close()
    }

    init {
        val lights = description.nodes
            .mapNotNull(NodeDesc::light)
            .mapNotNull(description.lights::getOrNull)
        val castsShadows = lights.any(LightDesc::cast_shadows)
        frame = decode(core.frame())
        look = lookFactory.invoke(
            stage = stage.stage,
            view = description.view,
            folder = folder,
        )
        look.apply(description.environment, castsShadows)
        val compileVariants = buildCompileVariants(
            stage = stage.stage,
            description = description,
            firstVisible = frame.node_visible,
            sceneLights = lights,
            castsShadows = castsShadows,
        )
        materials = materialsFactory.invoke(
            engine = engine,
            folder = folder,
            paramsRoot = if (loaded.isPacked) PACKED_MATERIALS else MATERIALS,
            compileVariants = compileVariants,
            description = description,
        )
        router = routerFactory.invoke(
            engine = engine,
            stage = stage,
            look = look,
            materials = materials,
            activeCamera = activeCamera,
        )
        meshBuilder = meshBuilderFactory.invoke(
            engine = engine,
            stage = stage.stage,
            description = description,
            castsShadows = castsShadows,
            folder = folder,
            materials = materials,
            router = router,
            nodeState = nodeState,
        )
        logUnsupported()
        build()
    }

    private companion object {
        const val PACKED_MATERIALS = "packed/materials"
        const val MATERIALS = "materials"
        const val DEFAULT_APERTURE = 16f
        const val DEFAULT_SHUTTER_RATE = 125
        const val DEFAULT_ISO = 100f
        const val MINIMUM_APERTURE = 0.5f
        const val MAXIMUM_APERTURE = 64f
        const val MAXIMUM_SHUTTER_RATE = 25_000
        val DEFAULT_SHUTTER: Duration = 1.seconds / DEFAULT_SHUTTER_RATE
        val MINIMUM_SHUTTER: Duration = 1.seconds / MAXIMUM_SHUTTER_RATE
        val MAXIMUM_SHUTTER: Duration = 60.seconds
    }
}
