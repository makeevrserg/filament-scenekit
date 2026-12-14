package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import kotlinx.coroutines.CoroutineDispatcher
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.MotionMode
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.motionMode
import ru.astrainteractive.scenekit.core.manifest.util.skippedMaterials
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import sceneapi.v1.Frame
import sceneapi.v1.LSystemDesc
import sceneapi.v1.ModuleFrame
import sceneapi.v1.NodeDesc
import sceneapi.v1.SceneDescription
import kotlin.time.Duration
import kotlin.time.TimeSource

internal class SceneDeferredBuilder(
    private val engine: Engine,
    private val folder: SceneFolder,
    private val description: SceneDescription,
    private val materials: MaterialLibrary,
    private val geometry: SceneGeometryStore,
    private val meshBuilder: SceneMeshBuilder,
    private val moduleRenderer: SceneModuleRenderer,
    private val nodeState: SceneNodeState,
    private val options: RenderOptions,
    private val logger: SceneLogger,
) {
    private val deferredTasks = LinkedHashSet<DeferredTask>()
    private val pendingMeshes = LinkedHashMap<Int, NodeDesc>()
    private var stats = DeferredStats.EMPTY

    val pendingLsystems: LinkedHashSet<GeneratedMesh> = LinkedHashSet()
    var isDeferring: Boolean = false
        private set

    private fun selectModuleKind(module: ModuleFrame): MeshKind {
        val isVertexMotion = module.motion != null && options.motionMode == MotionMode.VERTEX
        return if (isVertexMotion) MeshKind.MOTION else MeshKind.INSTANCED
    }

    private fun prepareLsystemMaterials(recipe: LSystemDesc, priority: Material.CompilerPriorityQueue) {
        val trunk = recipe.trunk_material?.takeIf { id -> id !in options.skippedMaterials }
        if (trunk != null) {
            val kind = if (materials.catalog.hasFlow(trunk)) MeshKind.FLOW else MeshKind.GENERATED
            materials.catalog.prepare(
                id = trunk,
                kind = kind,
                priority = priority,
            )
        }
        recipe.pen_materials
            .filter { id -> id !in options.skippedMaterials }
            .forEach { id ->
                materials.catalog.prepare(
                    id = id,
                    kind = MeshKind.GENERATED,
                    priority = priority,
                )
            }
    }

    suspend fun prewarmFirstFrameMaterials(frame: Frame, dispatcher: CoroutineDispatcher) {
        nodeState.readVisibility(frame.node_visible)
        val priority = Material.CompilerPriorityQueue.HIGH
        val requests = mutableListOf<MaterialWarmRequest>()
        description.nodes.forEachIndexed { index, node ->
            val block = node.datablock?.let(description.datablocks::getOrNull)
            if (block == null || !meshBuilder.isDrawnMesh(node) || !nodeState.isVisible(index)) return@forEachIndexed
            val kind = if (block.procedural != null) MeshKind.GENERATED else MeshKind.IMPORTED
            meshBuilder.findMaterialIds(block).forEach { id ->
                requests += MaterialWarmRequest(id = id, kind = kind)
            }
        }
        frame.generators.forEach { generator ->
            val isShown = generator.node?.let(nodeState::isVisible) == true
            generator.modules.forEach { module ->
                val block = module.datablock?.let(description.datablocks::getOrNull)
                if (block == null || !isShown || module.count <= 0) return@forEach
                val kind = selectModuleKind(module)
                meshBuilder.findMaterialIds(block).forEach { id ->
                    requests += MaterialWarmRequest(id = id, kind = kind)
                }
            }
        }
        frame.lsystems.forEach { lsystem ->
            val recipe = lsystem.lsystem?.let(description.lsystems::getOrNull)
            if (recipe == null || lsystem.node?.let(nodeState::isVisible) != true) return@forEach
            val trunk = recipe.trunk_material?.takeIf { id -> id !in options.skippedMaterials }
            if (trunk != null) {
                val kind = if (materials.catalog.hasFlow(trunk)) MeshKind.FLOW else MeshKind.GENERATED
                requests += MaterialWarmRequest(id = trunk, kind = kind)
            }
            recipe.pen_materials
                .filter { id -> id !in options.skippedMaterials }
                .forEach { id -> requests += MaterialWarmRequest(id = id, kind = MeshKind.GENERATED) }
        }
        materials.catalog.prepareBatch(
            requests = requests,
            priority = priority,
            dispatcher = dispatcher,
        )
        engine.flush()
    }

    fun deferMeshNode(index: Int, node: NodeDesc) {
        if (!meshBuilder.isDrawnMesh(node)) return
        val block = node.datablock?.let(description.datablocks::getOrNull) ?: return
        val kind = if (block.procedural != null) MeshKind.GENERATED else MeshKind.IMPORTED
        pendingMeshes[index] = node
        meshBuilder.findMaterialIds(block).forEach { id ->
            deferredTasks += DeferredTask.WarmMaterial(id, kind)
            deferredTasks += DeferredTask.WarmImages(id)
        }
        deferredTasks += DeferredTask.BuildMesh(index)
    }

    fun buildVisiblePendingMeshes(frame: Frame) {
        if (pendingMeshes.isEmpty()) return
        val shown = pendingMeshes.keys.filter(nodeState::isVisible)
        shown.forEach { index ->
            val node = pendingMeshes.remove(index) ?: return@forEach
            meshBuilder.buildMeshNode(
                index = index,
                node = node,
                deformers = frame.deformers,
            )
        }
    }

    fun enqueueHiddenLsystems(frame: Frame, generatedMeshes: List<GeneratedMesh>) {
        generatedMeshes.forEach { mesh ->
            if (nodeState.isVisible(mesh.node)) return@forEach
            pendingLsystems += mesh
            val recipe = frame.lsystems.getOrNull(mesh.slot)?.lsystem?.let(description.lsystems::getOrNull)
            if (recipe != null) deferredTasks += DeferredTask.WarmLsystem(recipe)
            deferredTasks += DeferredTask.BuildLsystem(mesh)
        }
    }

    fun beginDeferredPhase() {
        isDeferring = true
    }

    fun finalizeInitialQueue(frame: Frame) {
        frame.generators.forEachIndexed { generator, state ->
            val isShown = state.node?.let(nodeState::isVisible) == true
            state.modules.forEachIndexed { slot, module ->
                val block = module.datablock?.let(description.datablocks::getOrNull)
                if (block != null && !(isShown && module.count > 0)) {
                    val kind = selectModuleKind(module)
                    meshBuilder.findMaterialIds(block).forEach { id ->
                        deferredTasks += DeferredTask.WarmMaterial(id, kind)
                        deferredTasks += DeferredTask.WarmImages(id)
                    }
                }
                val built = moduleRenderer.moduleSlots.getOrNull(generator)?.getOrNull(slot)
                if (built != null && built.chunks == null) deferredTasks += DeferredTask.BuildModule(generator, slot)
            }
        }
        isDeferring = deferredTasks.isNotEmpty()
        if (!isDeferring) {
            geometry.finishPreparing()
            folder.releaseCache()
        }
        materials.compileTracker.finishLoading(hasDeferredWork = isDeferring)
    }

    fun buildDeferred(
        budget: Duration,
        frame: Frame,
        applyLsystem: (GeneratedMesh) -> Unit,
    ) {
        if (!isDeferring) return
        val deadline = TimeSource.Monotonic.markNow() + budget
        stats = stats.copy(calls = stats.calls + 1)
        do {
            val task = deferredTasks.first()
            deferredTasks.remove(task)
            val started = TimeSource.Monotonic.markNow()
            when (task) {
                is DeferredTask.WarmMaterial -> materials.catalog.prepare(
                    id = task.id,
                    kind = task.kind,
                    priority = Material.CompilerPriorityQueue.LOW,
                )
                is DeferredTask.WarmImages -> materials.catalog.buildImageArrays(task.id)
                is DeferredTask.WarmLsystem -> prepareLsystemMaterials(task.recipe, Material.CompilerPriorityQueue.LOW)
                is DeferredTask.BuildMesh -> pendingMeshes.remove(task.node)?.let { node ->
                    meshBuilder.buildMeshNode(
                        index = task.node,
                        node = node,
                        deformers = frame.deformers,
                    )
                }
                is DeferredTask.BuildModule -> {
                    val module = moduleRenderer.moduleSlots.getOrNull(task.generator)?.getOrNull(task.slot)
                    val node = frame.generators.getOrNull(task.generator)?.node
                    if (module != null && node != null && module.chunks == null) {
                        moduleRenderer.buildModuleChunks(module, node)
                    }
                }
                is DeferredTask.BuildLsystem -> if (pendingLsystems.remove(task.mesh)) applyLsystem.invoke(task.mesh)
            }
            val spent = started.elapsedNow()
            stats = stats.copy(
                steps = stats.steps + 1,
                total = stats.total + spent,
                maxStep = maxOf(stats.maxStep, spent),
            )
        } while (deferredTasks.isNotEmpty() && !deadline.hasPassedNow())
        engine.flush()
        if (deferredTasks.isEmpty()) {
            isDeferring = false
            geometry.finishPreparing()
            folder.releaseCache()
            materials.compileTracker.finishDeferredLoading()
            val message = "scene=${folder.name} steps=${stats.steps} calls=${stats.calls} " +
                "total=${stats.total.formatMillis()}ms maxStep=${stats.maxStep.formatMillis()}ms"
            logger.info(LOG_TAG, message)
        }
    }

    private data class DeferredStats(
        val steps: Int,
        val calls: Int,
        val total: Duration,
        val maxStep: Duration,
    ) {
        companion object {
            val EMPTY = DeferredStats(
                steps = 0,
                calls = 0,
                total = Duration.ZERO,
                maxStep = Duration.ZERO,
            )
        }
    }

    private companion object {
        const val LOG_TAG = "SceneKitDeferred"
    }
}
