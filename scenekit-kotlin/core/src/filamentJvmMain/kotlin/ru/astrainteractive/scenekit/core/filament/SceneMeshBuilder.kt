package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Box
import com.google.android.filament.Engine
import com.google.android.filament.EntityManager
import com.google.android.filament.LightManager
import com.google.android.filament.RenderableManager
import com.google.android.filament.Scene
import com.sun.jna.Pointer
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.findNumber
import ru.astrainteractive.scenekit.core.manifest.util.isDebug
import ru.astrainteractive.scenekit.core.manifest.util.isDrawClonerSources
import ru.astrainteractive.scenekit.core.manifest.util.resolveLightScale
import ru.astrainteractive.scenekit.core.manifest.util.skippedMaterials
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.util.shouldCastShadows
import ru.astrainteractive.scenekit.core.util.sliceLittleEndianRegion
import ru.astrainteractive.scenekit.core.util.toFilamentLightType
import ru.astrainteractive.scenekit.core.util.toLittleEndianByteArray
import sceneapi.v1.DatablockDesc
import sceneapi.v1.DeformerState
import sceneapi.v1.NodeDesc
import sceneapi.v1.NodeKind
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.SceneDescription
import uniffi.sk_ffi.SkCore

internal class SceneMeshBuilder(
    private val engine: Engine,
    private val scene: Scene,
    private val core: SkCore,
    private val description: SceneDescription,
    private val materials: MaterialLibrary,
    private val geometry: SceneGeometryStore,
    private val nodeState: SceneNodeState,
    private val options: RenderOptions,
    private val castsShadows: Boolean,
    private val deformedNodeIndexes: Set<Int>,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val transforms = engine.transformManager
    private val entities = EntityManager.get()
    private val geometryByDatablock = HashMap<String, DatablockGeometry?>()
    private val deformedNodes = mutableListOf<DeformedNode>()

    val meshNodes: MutableList<MeshNode> = mutableListOf()
    val lightNodes: MutableList<LightNode> = mutableListOf()

    private fun destroyEntity(entity: Int) {
        scene.remove(entity)
        engine.destroyEntity(entity)
        entities.destroy(entity)
    }

    private fun computeUnionBox(drawables: List<Drawable>): Box {
        if (drawables.size == 1) return drawables.first().part.box
        var minX = Float.POSITIVE_INFINITY
        var minY = Float.POSITIVE_INFINITY
        var minZ = Float.POSITIVE_INFINITY
        var maxX = Float.NEGATIVE_INFINITY
        var maxY = Float.NEGATIVE_INFINITY
        var maxZ = Float.NEGATIVE_INFINITY
        drawables.forEach { drawable ->
            val center = drawable.part.box.center
            val extent = drawable.part.box.halfExtent
            minX = minOf(minX, center[0] - extent[0])
            minY = minOf(minY, center[1] - extent[1])
            minZ = minOf(minZ, center[2] - extent[2])
            maxX = maxOf(maxX, center[0] + extent[0])
            maxY = maxOf(maxY, center[1] + extent[1])
            maxZ = maxOf(maxZ, center[2] + extent[2])
        }
        return Box(
            (minX + maxX) * 0.5f,
            (minY + maxY) * 0.5f,
            (minZ + maxZ) * 0.5f,
            (maxX - minX) * 0.5f,
            (maxY - minY) * 0.5f,
            (maxZ - minZ) * 0.5f,
        )
    }

    private fun applyDeformer(revision: Long, node: DeformedNode) {
        if (revision == node.revision) return
        node.updateRevision(revision)
        node.parts.forEachIndexed { partIndex, part ->
            val bent = core.deformCachedPart(node.uid, partIndex.toUInt()) ?: return@forEachIndexed
            val buffer = Pointer(bent.address.toLong()).getByteBuffer(0, bent.length.toLong())
            val positions = buffer.sliceLittleEndianRegion(bent.positions)
            val normals = if (bent.normals.length > 0u) {
                buffer.sliceLittleEndianRegion(bent.normals).asFloatBuffer()
            } else {
                null
            }
            val tangents = if (bent.tangents.length > 0u) {
                buffer.sliceLittleEndianRegion(bent.tangents)
            } else {
                null
            }
            geometry.reshape(
                part = part,
                positions = positions,
                normals = normals,
                tangents = tangents,
            )
        }
    }

    fun isDrawnMesh(node: NodeDesc): Boolean {
        val isHiddenSource = node.cloner_source && !options.isDrawClonerSources
        return node.kind == NodeKind.NODE_KIND_MESH && !isHiddenSource
    }

    fun findMaterialIds(block: DatablockDesc): List<String> {
        val procedural = block.procedural
        val ids = if (procedural != null) {
            listOfNotNull(procedural.material)
        } else {
            block.primitives?.primitives.orEmpty().mapNotNull(PrimitiveDesc::material)
        }
        return ids.filter { id -> id !in options.skippedMaterials }
    }

    fun resolveGeometry(block: DatablockDesc): DatablockGeometry? {
        return geometryByDatablock.getOrPut(block.uid) { geometry.build(block) }
    }

    fun buildRenderable(
        drawables: List<Drawable>,
        instanceCount: Int?,
        isDeformed: Boolean = false,
    ): Int {
        val entity = entities.create()
        transforms.create(entity)
        val hasAdditive = drawables.any { item -> materials.catalog.resolveBlending(item.materialId) == "add" }
        val shadows = castsShadows && !hasAdditive
        val builder = RenderableManager.Builder(drawables.size)
            .boundingBox(computeUnionBox(drawables))
            .culling(instanceCount == null && !isDeformed)
            .castShadows(shadows)
            .receiveShadows(shadows)
        drawables.forEachIndexed { index, drawable ->
            builder.geometry(
                index,
                RenderableManager.PrimitiveType.TRIANGLES,
                drawable.part.vertices,
                drawable.part.indices,
            )
            builder.material(index, drawable.instance)
        }
        instanceCount?.let(builder::instances)
        builder.build(engine, entity)
        return entity
    }

    fun buildMeshNode(
        index: Int,
        node: NodeDesc,
        deformers: List<DeformerState>,
    ) {
        if (node.cloner_source && !options.isDrawClonerSources) return
        val block = node.datablock?.let(description.datablocks::getOrNull) ?: return
        val isDeformed = index in deformedNodeIndexes
        val built = if (isDeformed) {
            geometry.build(block)?.also { created ->
                created.parts.forEachIndexed { partIndex, part ->
                    val data = part.data
                    core.registerDeformPart(
                        node.uid,
                        partIndex.toUInt(),
                        data.positions.toLittleEndianByteArray(),
                        (data.normals ?: FloatArray(0)).toLittleEndianByteArray(),
                        (data.uvs ?: FloatArray(0)).toLittleEndianByteArray(),
                        data.indices.toLittleEndianByteArray(),
                    )
                }
                deformedNodes += DeformedNode(
                    node = index,
                    uid = node.uid,
                    parts = created.parts,
                )
            }
        } else {
            resolveGeometry(block)
        }
        val geo = built ?: return
        val kind = if (geo.isProcedural) MeshKind.GENERATED else MeshKind.IMPORTED
        val drawables = geo.parts.mapNotNull { part ->
            val id = part.materialId?.takeIf { candidate -> candidate !in options.skippedMaterials }
                ?: return@mapNotNull null
            materials.resolveSharedInstance(id, kind)?.let { instance ->
                Drawable(
                    part = part,
                    materialId = id,
                    instance = instance,
                )
            }
        }
        if (drawables.isEmpty()) {
            logger.warn(LOG_TAG, "mesh node ${node.name} has no drawable material")
            return
        }
        val entity = buildRenderable(
            drawables = drawables,
            instanceCount = null,
            isDeformed = isDeformed,
        )
        nodeState.setWorld(entity, index)
        meshNodes += MeshNode(index, entity)
        val deformerState = deformers.firstOrNull { state -> state.node == index } ?: return
        val deformed = deformedNodes.firstOrNull { target -> target.node == index } ?: return
        applyDeformer(deformerState.revision, deformed)
    }

    fun buildLightNode(index: Int, node: NodeDesc) {
        val light = node.light?.let(description.lights::getOrNull) ?: return
        val type = light.toFilamentLightType()
        val entity = entities.create()
        transforms.create(entity)
        val lights = engine.lightManager
        LightManager.Builder(type)
            .direction(
                0f,
                0f,
                -1f,
            )
            .castShadows(light.shouldCastShadows(options))
            .build(engine, entity)
        val instance = lights.getInstance(entity)
        val color = light.color
        lights.setColor(
            instance,
            color?.r ?: 1f,
            color?.g ?: 1f,
            color?.b ?: 1f,
        )
        if (type == LightManager.Type.SPOT) {
            lights.setSpotLightCone(
                instance,
                light.inner_cone,
                light.outer_cone,
            )
        }
        val intensity = light.intensity * options.resolveLightScale(light.id)
        ScenePropertyRouter.applyLightIntensity(
            lights = lights,
            instance = instance,
            type = type,
            value = intensity,
        )
        val falloff = options.findNumber("lightrange.${light.id}") ?: light.range.takeIf { range -> range > 0f }
        falloff?.let { value -> lights.setFalloff(instance, value) }
        if (options.isDebug) {
            val message = "debug light ${light.id} type=$type set=$intensity " +
                "get=${lights.getIntensity(instance)} cone=${light.inner_cone}/${light.outer_cone}"
            logger.info(LOG_TAG, message)
        }
        lightNodes += LightNode(
            node = index,
            entity = entity,
            light = light,
            initialIntensity = intensity,
        )
    }

    fun applyDeformers(deformers: List<DeformerState>) {
        deformers.forEach { state ->
            val node = deformedNodes.firstOrNull { deformed -> deformed.node == state.node } ?: return@forEach
            applyDeformer(state.revision, node)
        }
    }

    override fun close() {
        meshNodes.forEach { node -> destroyEntity(node.entity) }
        lightNodes.forEach { node -> destroyEntity(node.entity) }
        meshNodes.clear()
        lightNodes.clear()
    }

    private companion object {
        const val LOG_TAG = "SceneKitMesh"
    }
}
