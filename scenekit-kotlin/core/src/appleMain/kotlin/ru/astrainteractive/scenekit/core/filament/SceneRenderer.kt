package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import kotlinx.cinterop.ByteVar
import kotlinx.cinterop.CPointer
import kotlinx.cinterop.FloatVar
import kotlinx.cinterop.plus
import kotlinx.cinterop.readBytes
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.toCPointer
import okio.ByteString
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.model.SceneLoadError
import ru.astrainteractive.scenekit.filamentapple.SKFLightDirectional
import ru.astrainteractive.scenekit.filamentapple.SKFLightPoint
import ru.astrainteractive.scenekit.filamentapple.SKFLightSpot
import ru.astrainteractive.scenekit.filamentapple.skf_engine_flush
import ru.astrainteractive.scenekit.filamentapple.skf_engine_flush_and_wait
import ru.astrainteractive.scenekit.filamentapple.skf_entity_create
import ru.astrainteractive.scenekit.filamentapple.skf_entity_destroy
import ru.astrainteractive.scenekit.filamentapple.skf_light_create
import ru.astrainteractive.scenekit.filamentapple.skf_light_set_color
import ru.astrainteractive.scenekit.filamentapple.skf_light_set_falloff
import ru.astrainteractive.scenekit.filamentapple.skf_light_set_spot_cone
import ru.astrainteractive.scenekit.filamentapple.skf_renderable_begin
import ru.astrainteractive.scenekit.filamentapple.skf_renderable_build
import ru.astrainteractive.scenekit.filamentapple.skf_renderable_geometry
import ru.astrainteractive.scenekit.filamentapple.skf_renderable_material
import ru.astrainteractive.scenekit.filamentapple.skf_stage_add
import ru.astrainteractive.scenekit.filamentapple.skf_stage_remove
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_camera_model
import ru.astrainteractive.scenekit.filamentapple.skf_stage_set_exposure
import ru.astrainteractive.scenekit.filamentapple.skf_transform_set
import sceneapi.v1.CameraDesc
import sceneapi.v1.Command
import sceneapi.v1.DatablockDesc
import sceneapi.v1.Frame
import sceneapi.v1.LightDesc
import sceneapi.v1.LightType
import sceneapi.v1.NodeDesc
import sceneapi.v1.NodeKind
import sceneapi.v1.Reset
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.FrameView
import uniffi.sk_ffi.SkCore
import uniffi.sk_ffi.SkException

internal class SceneRenderer(
    private val stage: SceneStage,
    folder: SceneFolder,
) {
    private val engine: CPointer<SKFEngine> = stage.engine
    private val core: SkCore
    private val description: SceneDescription
    private val cameraNode: Int
    private val activeCamera: CameraDesc?
    private val castsShadows: Boolean
    private val look: SceneLook
    private val materials: MaterialLibrary
    private val geometry: GeometryFactory
    private val router: ScenePropertyRouter
    private val geometryByDatablock = HashMap<String, DatablockGeometry?>()
    private val meshNodes = ArrayList<MeshNode>()
    private val lightNodes = ArrayList<LightNode>()
    private val nodeChanged: BooleanArray
    private var frame: Frame
    private var dataBase: CPointer<ByteVar>? = null
    private var dataLength: Int = 0
    private var seenRevision: Long = 0
    private var isFullApplyPending: Boolean = true
    private var visible: ByteString = ByteString.EMPTY

    init {
        val packed = folder.readOrNull(PACKED_MANIFEST) { readByteArray() }
        val manifest = packed ?: folder.readOrNull(MANIFEST) { readByteArray() }
            ?: throw SceneLoadError("no manifest.json or packed/manifest.json in ${folder.name}", null)
        core = SkCore.loadBytes(manifestJson = manifest, moduleColors = false)
        description = SceneDescription.ADAPTER.decode(core.description())
        cameraNode = description.camera_node ?: -1
        activeCamera = description.nodes.getOrNull(cameraNode)?.camera?.let(description.cameras::getOrNull)
        nodeChanged = BooleanArray(description.nodes.size)
        val lights = description.nodes.mapNotNull { node -> node.light?.let(description.lights::getOrNull) }
        castsShadows = lights.any(LightDesc::cast_shadows)
        frame = decode(core.frame())
        look = SceneLook(stage.stage, description.view, folder)
        look.apply(description.environment, castsShadows)
        val compileVariants = CompileVariants.build(stage.stage, description, frame.node_visible, lights, castsShadows)
        materials = MaterialLibrary(
            engine = engine,
            folder = folder,
            paramsRoot = if (packed != null) PACKED_MATERIALS else MATERIALS,
            compileVariants = compileVariants,
            textures = MaterialTextures(engine, folder, description),
        )
        geometry = GeometryFactory(engine, folder)
        router = ScenePropertyRouter(engine, stage, look, materials, activeCamera)
        logUnsupported()
        build()
    }

    fun step(seconds: Float) {
        val view = core.tick(seconds)
        val isPlain = !view.changed && view.revision.toLong() == seenRevision + 1
        if (isPlain) {
            readData(view)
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
        } catch (exception: SkException) {
            logScene("reset refused: ${exception.message}")
            return
        }
        frame = decode(core.frame())
        applyFrame()
    }

    fun close() {
        skf_engine_flush_and_wait(engine)
        (meshNodes.map(MeshNode::entity) + lightNodes.map(LightNode::entity)).forEach { entity ->
            skf_stage_remove(stage.stage, entity)
            skf_entity_destroy(engine, entity)
        }
        meshNodes.clear()
        lightNodes.clear()
        geometry.close()
        materials.close()
        core.close()
    }

    private fun build() {
        readVisibility()
        prepareFirstFrameMaterials()
        skf_engine_flush(engine)
        description.nodes.forEachIndexed { index, node ->
            when (node.kind) {
                NodeKind.NODE_KIND_MESH -> buildMeshNode(index, node)
                NodeKind.NODE_KIND_LIGHT -> buildLightNode(index, node)
                else -> Unit
            }
        }
        geometry.finishPreparing()
        router.buildRoutes(description.property_pointers, lightNodes)
        applyAperture(activeCamera?.aperture ?: DEFAULT_APERTURE)
        activeCamera?.let { lens -> stage.setLens(lens.yfov, lens.near, lens.far) }
        applyFrame()
    }

    private fun applyFrame() {
        val isFull = isFullApplyPending
        isFullApplyPending = false
        router.apply(frame.properties)
        nodeChanged.fill(isFull)
        frame.changed_nodes.filter { node -> node in nodeChanged.indices }.forEach { node -> nodeChanged[node] = true }
        val isVisibilityPass = readVisibility() || isFull
        meshNodes.forEach { mesh ->
            if (nodeChanged[mesh.node]) applyWorld(mesh.entity, mesh.node)
            if (isVisibilityPass) mesh.isInScene = toggle(mesh.entity, mesh.isInScene, isVisible(mesh.node))
        }
        lightNodes.forEach { light ->
            if (nodeChanged[light.node]) applyWorld(light.entity, light.node)
            if (isVisibilityPass) light.isInScene = toggle(light.entity, light.isInScene, isVisible(light.node))
        }
        if (cameraNode in nodeChanged.indices && nodeChanged[cameraNode]) {
            findWorld(cameraNode)?.let { matrix -> skf_stage_set_camera_model(stage.stage, matrix) }
        }
        stage.isStale = true
    }

    private fun decode(view: FrameView): Frame {
        if (view.revision.toLong() != seenRevision + 1) isFullApplyPending = true
        seenRevision = view.revision.toLong()
        readData(view)
        val message = view.messageAddress.toLong().toCPointer<ByteVar>() ?: return Frame()
        return Frame.ADAPTER.decode(message.readBytes(view.messageLength.toInt()))
    }

    private fun readData(view: FrameView) {
        dataBase = view.dataAddress.toLong().toCPointer()
        dataLength = view.dataLength.toInt()
    }

    private fun readVisibility(): Boolean {
        val flags = frame.node_visible
        if (visible == flags) return false
        visible = flags
        return true
    }

    private fun isVisible(node: Int): Boolean = node in 0 until visible.size && visible[node].toInt() != 0

    private fun toggle(entity: UInt, current: Boolean, show: Boolean): Boolean {
        if (show == current) return current
        if (show) skf_stage_add(stage.stage, entity) else skf_stage_remove(stage.stage, entity)
        return show
    }

    private fun findWorld(node: Int): CPointer<FloatVar>? {
        val worlds = frame.node_worlds ?: return null
        val base = dataBase ?: return null
        val count = minOf(worlds.length, dataLength - worlds.offset) / MATRIX_BYTES
        if (node !in 0 until count) return null
        return (base + (worlds.offset + node * MATRIX_BYTES).toLong())?.reinterpret()
    }

    private fun applyWorld(entity: UInt, node: Int) {
        findWorld(node)?.let { matrix -> skf_transform_set(engine, entity, matrix) }
    }

    private fun applyAperture(fNumber: Float) {
        val aperture = fNumber.coerceIn(MINIMUM_APERTURE, MAXIMUM_APERTURE)
        val defaultShutter = 1f / DEFAULT_SHUTTER_RATE
        val scale = (aperture * aperture) / (DEFAULT_APERTURE * DEFAULT_APERTURE)
        val shutter = (defaultShutter * scale).coerceIn(1f / MAXIMUM_SHUTTER_RATE, MAXIMUM_SHUTTER_SECONDS)
        skf_stage_set_exposure(stage.stage, aperture, shutter, DEFAULT_ISO * defaultShutter * scale / shutter)
    }

    private fun findDatablock(node: NodeDesc): DatablockDesc? = node.datablock?.let(description.datablocks::getOrNull)

    private fun findMaterialIds(block: DatablockDesc): List<String> {
        val procedural = block.procedural
        if (procedural != null) return listOfNotNull(procedural.material)
        return block.primitives?.primitives.orEmpty().mapNotNull { primitive -> primitive.material }
    }

    private fun prepareFirstFrameMaterials() {
        description.nodes.forEachIndexed { index, node ->
            val block = findDatablock(node)
            val isDrawn = node.kind == NodeKind.NODE_KIND_MESH && !node.cloner_source && isVisible(index)
            if (block == null || !isDrawn) return@forEachIndexed
            val kind = if (block.procedural != null) MeshKind.GENERATED else MeshKind.IMPORTED
            findMaterialIds(block).forEach { id -> materials.prepare(id, kind) }
        }
    }

    private fun buildMeshNode(index: Int, node: NodeDesc) {
        if (node.cloner_source) return
        val block = findDatablock(node) ?: return
        val built = geometryByDatablock.getOrPut(block.uid) { geometry.build(block) } ?: return
        val kind = if (built.isProcedural) MeshKind.GENERATED else MeshKind.IMPORTED
        val drawables = built.parts.mapNotNull { part ->
            val id = part.materialId ?: return@mapNotNull null
            materials.resolveShared(id, kind)?.let { instance -> Drawable(part, id, instance) }
        }
        if (drawables.isEmpty()) {
            logScene("mesh node ${node.name} has no drawable material")
            return
        }
        val entity = buildRenderable(drawables)
        applyWorld(entity, index)
        meshNodes += MeshNode(index, entity)
    }

    private fun buildRenderable(drawables: List<Drawable>): UInt {
        val entity = skf_entity_create(engine, true)
        val shadows = castsShadows && drawables.none { drawable -> materials.findBlending(drawable.materialId) == "add" }
        val builder = skf_renderable_begin(drawables.size.toULong())
        drawables.forEachIndexed { index, drawable ->
            val part = drawable.part
            skf_renderable_geometry(builder, index.toULong(), part.vertices, part.indices, 0u, part.indexCount.toULong())
            skf_renderable_material(builder, index.toULong(), drawable.instance)
        }
        skf_renderable_build(builder, engine, entity, drawables.first().part.box.toCValue(), shadows, shadows, 0u)
        return entity
    }

    private fun buildLightNode(index: Int, node: NodeDesc) {
        val light = node.light?.let(description.lights::getOrNull) ?: return
        val type = when (light.light_type) {
            LightType.LIGHT_TYPE_POINT -> SKFLightPoint
            LightType.LIGHT_TYPE_SPOT -> SKFLightSpot
            else -> SKFLightDirectional
        }
        val entity = skf_entity_create(engine, true)
        skf_light_create(engine, entity, type, light.cast_shadows)
        val color = light.color
        skf_light_set_color(engine, entity, color?.r ?: 1f, color?.g ?: 1f, color?.b ?: 1f)
        if (type == SKFLightSpot) skf_light_set_spot_cone(engine, entity, light.inner_cone, light.outer_cone)
        router.applyIntensity(entity, light.light_type, light.intensity)
        if (light.range > 0f) skf_light_set_falloff(engine, entity, light.range)
        lightNodes += LightNode(index, entity, light)
    }

    private fun logUnsupported() {
        val isSupported = frame.generators.isEmpty() && frame.lsystems.isEmpty() && frame.deformers.isEmpty()
        if (isSupported) return
        val counts = "generators=${frame.generators.size} lsystems=${frame.lsystems.size} deformers=${frame.deformers.size}"
        logScene("not rendered on Apple yet: $counts")
    }

    private companion object {
        const val PACKED_MANIFEST = "packed/manifest.json"
        const val MANIFEST = "manifest.json"
        const val PACKED_MATERIALS = "packed/materials"
        const val MATERIALS = "materials"
        const val MATRIX_BYTES = 16 * Float.SIZE_BYTES
        const val DEFAULT_APERTURE = 16f
        const val DEFAULT_SHUTTER_RATE = 125f
        const val DEFAULT_ISO = 100f
        const val MINIMUM_APERTURE = 0.5f
        const val MAXIMUM_APERTURE = 64f
        const val MAXIMUM_SHUTTER_RATE = 25_000f
        const val MAXIMUM_SHUTTER_SECONDS = 60f
    }
}
