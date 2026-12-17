package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFEngine
import cnames.structs.SKFStage
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.util.toCValue
import ru.astrainteractive.scenekit.filamentapple.SKFLightDirectional
import ru.astrainteractive.scenekit.filamentapple.SKFLightPoint
import ru.astrainteractive.scenekit.filamentapple.SKFLightSpot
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
import ru.astrainteractive.scenekit.filamentapple.skf_stage_remove
import sceneapi.v1.DatablockDesc
import sceneapi.v1.LightType
import sceneapi.v1.NodeDesc
import sceneapi.v1.NodeKind
import sceneapi.v1.PrimitiveDesc
import sceneapi.v1.SceneDescription
import sceneapi.v1.Span

internal class SceneMeshBuilder(
    private val engine: CPointer<SKFEngine>,
    private val stage: CPointer<SKFStage>,
    private val description: SceneDescription,
    private val castsShadows: Boolean,
    private val materials: MaterialLibrary,
    private val geometry: SceneGeometryStore,
    private val router: ScenePropertyRouter,
    private val nodeState: SceneNodeState,
) {
    private val geometryByDatablock = HashMap<String, DatablockGeometry?>()

    val meshNodes: MutableList<MeshNode> = mutableListOf()
    val lightNodes: MutableList<LightNode> = mutableListOf()

    private fun findDatablock(node: NodeDesc): DatablockDesc? = node.datablock?.let(description.datablocks::getOrNull)

    fun prepareFirstFrameMaterials() {
        description.nodes.forEachIndexed { index, node ->
            val block = findDatablock(node)
            val isMesh = node.kind == NodeKind.NODE_KIND_MESH
            val isDrawn = isMesh && !node.cloner_source && nodeState.isVisible(index)
            if (block == null || !isDrawn) return@forEachIndexed
            val kind = if (block.procedural != null) MeshKind.GENERATED else MeshKind.IMPORTED
            val procedural = block.procedural
            val materialIds = if (procedural != null) {
                listOfNotNull(procedural.material)
            } else {
                block.primitives?.primitives.orEmpty().mapNotNull(PrimitiveDesc::material)
            }
            materialIds.forEach { id -> materials.prepare(id, kind) }
        }
    }

    fun buildMeshNode(index: Int, node: NodeDesc, worlds: Span?) {
        if (node.cloner_source) return
        val block = findDatablock(node) ?: return
        val built = geometryByDatablock.getOrPut(block.uid) { geometry.build(block) } ?: return
        val kind = if (built.isProcedural) MeshKind.GENERATED else MeshKind.IMPORTED
        val drawables = built.parts.mapNotNull { part ->
            val id = part.materialId ?: return@mapNotNull null
            materials.resolveShared(id, kind)?.let { instance ->
                Drawable(
                    part = part,
                    materialId = id,
                    instance = instance,
                )
            }
        }
        if (drawables.isEmpty()) {
            logScene("mesh node ${node.name} has no drawable material")
            return
        }
        val entity = skf_entity_create(engine, true)
        val isAdditive = drawables.any { drawable -> materials.findBlending(drawable.materialId) == ADDITIVE_BLENDING }
        val shadows = castsShadows && !isAdditive
        val builder = skf_renderable_begin(drawables.size.toULong())
        drawables.forEachIndexed { partIndex, drawable ->
            val part = drawable.part
            skf_renderable_geometry(
                builder,
                partIndex.toULong(),
                part.vertices,
                part.indices,
                0u,
                part.indexCount.toULong(),
            )
            skf_renderable_material(
                builder,
                partIndex.toULong(),
                drawable.instance,
            )
        }
        skf_renderable_build(
            builder,
            engine,
            entity,
            drawables.first().part.box.toCValue(),
            shadows,
            shadows,
            0u,
        )
        nodeState.applyWorld(
            worlds = worlds,
            entity = entity,
            node = index,
        )
        meshNodes += MeshNode(index, entity)
    }

    fun buildLightNode(index: Int, node: NodeDesc) {
        val light = node.light?.let(description.lights::getOrNull) ?: return
        val type = when (light.light_type) {
            LightType.LIGHT_TYPE_POINT -> SKFLightPoint
            LightType.LIGHT_TYPE_SPOT -> SKFLightSpot
            else -> SKFLightDirectional
        }
        val entity = skf_entity_create(engine, true)
        skf_light_create(
            engine,
            entity,
            type,
            light.cast_shadows,
        )
        val color = light.color
        skf_light_set_color(
            engine,
            entity,
            color?.r ?: 1f,
            color?.g ?: 1f,
            color?.b ?: 1f,
        )
        if (type == SKFLightSpot) {
            skf_light_set_spot_cone(
                engine,
                entity,
                light.inner_cone,
                light.outer_cone,
            )
        }
        router.applyIntensity(
            entity,
            light.light_type,
            light.intensity,
        )
        if (light.range > 0f) {
            skf_light_set_falloff(
                engine,
                entity,
                light.range,
            )
        }
        lightNodes += LightNode(
            index,
            entity,
            light,
        )
    }

    fun finishPreparing() {
        geometry.finishPreparing()
    }

    fun close() {
        val entities = meshNodes.map(MeshNode::entity) + lightNodes.map(LightNode::entity)
        entities.forEach { entity ->
            skf_stage_remove(stage, entity)
            skf_entity_destroy(engine, entity)
        }
        meshNodes.clear()
        lightNodes.clear()
        geometry.close()
    }

    fun interface Factory {
        operator fun invoke(
            engine: CPointer<SKFEngine>,
            stage: CPointer<SKFStage>,
            description: SceneDescription,
            castsShadows: Boolean,
            folder: SceneFolder,
            materials: MaterialLibrary,
            router: ScenePropertyRouter,
            nodeState: SceneNodeState,
        ): SceneMeshBuilder
    }

    private companion object {
        const val ADDITIVE_BLENDING = "add"
    }
}
