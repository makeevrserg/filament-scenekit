package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.EntityManager
import com.google.android.filament.Scene
import com.google.android.filament.Texture
import com.google.android.filament.TextureSampler
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.MotionMode
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.manifest.util.motionMode
import ru.astrainteractive.scenekit.core.manifest.util.skippedMaterials
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.pacing.memory.RenderBench
import ru.astrainteractive.scenekit.core.util.sliceRegion
import sceneapi.v1.GeneratorFrame
import sceneapi.v1.ModuleFrame
import sceneapi.v1.MotionFrame
import sceneapi.v1.SceneDescription
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.LongBuffer

internal class SceneModuleRenderer(
    private val engine: Engine,
    private val scene: Scene,
    private val motionPasses: MutableList<MotionPass>,
    private val description: SceneDescription,
    private val materials: MaterialLibrary,
    private val meshBuilder: SceneMeshBuilder,
    private val nodeState: SceneNodeState,
    private val options: RenderOptions,
    private val bench: RenderBench,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val entities = EntityManager.get()
    private val instanceSampler = TextureSampler(
        TextureSampler.MinFilter.NEAREST,
        TextureSampler.MagFilter.NEAREST,
        TextureSampler.WrapMode.CLAMP_TO_EDGE,
    )
    private val chunkRows = minOf(MAX_INSTANCE_ROWS, Texture.getMaxTextureSize(engine, Texture.Sampler.SAMPLER_2D))
    private var motionUniforms = FloatArray(0)

    val moduleSlots: ArrayList<ArrayList<ModuleInstances?>> = ArrayList()

    private fun destroyModule(module: ModuleInstances) {
        module.chunks.orEmpty().forEach { chunk ->
            scene.remove(chunk.entity)
            engine.destroyEntity(chunk.entity)
            entities.destroy(chunk.entity)
            chunk.drawables.forEach { drawable -> materials.release(drawable.materialId, drawable.instance) }
            chunk.pass?.let(::destroyPass)
            materials.instanceUploader.releaseTexture(chunk.texture)
        }
    }

    private fun destroyPass(pass: MotionPass) {
        motionPasses.remove(pass)
        pass.close()
    }

    private fun resolvePassMaterial(parts: List<GeometryPart>): Material? {
        return parts.firstNotNullOfOrNull { part ->
            val id = part.materialId?.takeIf { candidate -> candidate !in options.skippedMaterials }
            val state = id?.let(materials.catalog::resolveState)
            state?.let {
                materials.catalog.resolveShader(
                    params = it.params,
                    kind = MeshKind.MOTION_PASS,
                    priority = Material.CompilerPriorityQueue.HIGH,
                )?.material
            }
        }
    }

    private fun isBasisUnchanged(
        basis: LongArray,
        values: LongBuffer,
        rows: Int,
    ): Boolean {
        for (row in 0 until rows) {
            val source = row * ROW_LONGS
            val kept = row * BASIS_LONGS
            for (index in 0 until BASIS_LONGS) {
                if (values.get(source + index) != basis[kept + index]) return false
            }
        }
        return true
    }

    private fun uploadMotion(
        module: ModuleInstances,
        motion: MotionFrame,
        data: ByteBuffer,
    ) {
        val table = motion.table
        if (table != null && module.tableRevision != motion.table_revision) {
            var offset = table.offset
            val end = table.offset + table.length
            module.chunks.orEmpty().forEach { chunk ->
                val length = chunk.rows * motion.width * TEXEL_BYTES
                if (offset + length > end) return@forEach
                materials.instanceUploader.uploadInstances(chunk.texture, data.sliceRegion(offset, length))
                bench.recordUpload(length)
                offset += length
            }
            module.updateTableRevision(motion.table_revision)
        }
        val uniforms = motion.uniforms ?: return
        val floats = uniforms.length / Float.SIZE_BYTES
        if (motionUniforms.size != floats) motionUniforms = FloatArray(floats)
        data
            .sliceRegion(uniforms.offset, uniforms.length)
            .order(ByteOrder.LITTLE_ENDIAN)
            .asFloatBuffer()
            .get(motionUniforms)
        module.chunks.orEmpty().forEach { chunk ->
            val pass = chunk.pass
            if (pass != null) {
                pass.setUniforms(motionUniforms)
            } else {
                chunk.drawables.forEach { drawable -> materials.setMotionUniforms(drawable.instance, motionUniforms) }
            }
        }
    }

    private fun uploadChunk(
        chunk: ModuleChunk,
        rows: ByteBuffer,
        positionsOnly: Boolean,
    ) {
        if (positionsOnly && chunk.hasUploadedFullBasis) {
            val uploaded = materials.instanceUploader.uploadInstancePositions(
                texture = chunk.texture,
                rows = rows,
                count = chunk.rows,
            )
            bench.recordUpload(uploaded)
            return
        }
        val values = rows.duplicate().order(ByteOrder.nativeOrder()).asLongBuffer()
        val basis = (chunk.basisCache as? ModuleChunk.BasisCache.Captured)?.values
        val isStaticBasis = basis != null && isBasisUnchanged(
            basis = basis,
            values = values,
            rows = chunk.rows,
        )
        if (isStaticBasis) {
            val uploaded = materials.instanceUploader.uploadInstancePositions(
                texture = chunk.texture,
                rows = rows,
                count = chunk.rows,
            )
            bench.recordUpload(uploaded)
            return
        }
        if (chunk.rows == chunk.capacityRows) {
            materials.instanceUploader.uploadInstances(chunk.texture, rows)
        } else {
            materials.instanceUploader.uploadInstanceRows(
                texture = chunk.texture,
                rows = rows,
                rowCount = chunk.rows,
            )
        }
        chunk.markFullBasisUploaded()
        bench.recordUpload(rows.remaining())
        when (chunk.basisCache) {
            is ModuleChunk.BasisCache.Captured -> chunk.invalidateBasis(BASIS_RETRY_FRAMES)
            is ModuleChunk.BasisCache.Cooldown -> chunk.stepBasisCooldown()
            ModuleChunk.BasisCache.Uncaptured -> {
                val captured = LongArray(chunk.rows * BASIS_LONGS)
                for (row in 0 until chunk.rows) {
                    for (index in 0 until BASIS_LONGS) {
                        captured[row * BASIS_LONGS + index] = values.get(row * ROW_LONGS + index)
                    }
                }
                chunk.captureBasis(captured)
            }
        }
    }

    private fun uploadTransforms(
        target: ModuleInstances,
        module: ModuleFrame,
        data: ByteBuffer,
    ) {
        val motion = module.motion
        if (motion != null) {
            uploadMotion(
                module = target,
                motion = motion,
                data = data,
            )
            return
        }
        val span = module.transforms ?: return
        var offset = span.offset
        val end = span.offset + span.length
        target.chunks.orEmpty().forEach { chunk ->
            val length = chunk.rows * SceneNodeState.MATRIX_SIZE * Float.SIZE_BYTES
            if (offset + length > end) return@forEach
            uploadChunk(
                chunk = chunk,
                rows = data.sliceRegion(offset, length),
                positionsOnly = module.positions_only,
            )
            offset += length
        }
    }

    private fun updateModule(
        generator: GeneratorFrame,
        module: ModuleFrame,
        existing: ModuleInstances?,
        data: ByteBuffer,
        isVisibilityPass: Boolean,
        isDeferring: Boolean,
    ): ModuleInstances? {
        val count = module.count
        val node = generator.node
        val motionWidth = module.motion?.width ?: 0
        val reused = existing?.takeIf { current ->
            val isSameBlock = current.datablock == module.datablock
            val isSameMotion = current.motionWidth == motionWidth
            val isReusableCount = if (motionWidth == 0 && current.capacity <= chunkRows) {
                count in 1..current.capacity
            } else {
                current.count == count
            }
            isReusableCount && isSameBlock && isSameMotion
        }
        if (reused == null) existing?.let(::destroyModule)
        if (count == 0 || node == null) return null
        val target = if (reused != null) {
            if (reused.count != count) {
                reused.updateCount(count)
                reused.chunks?.singleOrNull()?.let { chunk ->
                    chunk.updateRows(count)
                    val renderables = engine.renderableManager
                    renderables.setInstanceCount(renderables.getInstance(chunk.entity), count)
                }
            }
            reused
        } else {
            val capacity = if (motionWidth == 0 && count <= chunkRows) {
                maxOf(MIN_MODULE_CAPACITY, (count * GROWTH_NUMERATOR) / GROWTH_DENOMINATOR).coerceAtMost(chunkRows)
            } else {
                count
            }
            ModuleInstances(
                count = count,
                capacity = capacity,
                datablock = module.datablock,
                motionWidth = motionWidth,
            )
        }
        val isNew = reused == null
        val isMoved = isNew || nodeState.nodeChanged.getOrElse(node) { false }
        val wasCollapsed = target.isCollapsed
        if (isMoved) target.updateCollapsed(nodeState.isCollapsed(node))
        val isToggled = isNew || isVisibilityPass || wasCollapsed != target.isCollapsed
        val shouldShow = nodeState.isVisible(node) && !target.isCollapsed
        val isBuilt = target.chunks != null
        val chunks = target.chunks ?: if (shouldShow || !isDeferring) buildModuleChunks(target, node) else emptyList()
        if (target.revision != module.revision) {
            if (shouldShow) {
                uploadTransforms(
                    target = target,
                    module = module,
                    data = data,
                )
                target.updateRevision(module.revision)
            } else {
                chunks.forEach(ModuleChunk::invalidateFullBasis)
            }
        }
        chunks.forEach { chunk ->
            if (isMoved && isBuilt) nodeState.setWorld(chunk.entity, node)
            if (isToggled) {
                chunk.updateInScene(
                    nodeState.toggleEntity(
                        entity = chunk.entity,
                        isCurrentlyShown = chunk.isInScene,
                        shouldShow = shouldShow,
                    ),
                )
                chunk.pass?.isEnabled = chunk.isInScene
            }
        }
        return target
    }

    fun buildModuleChunks(module: ModuleInstances, node: Int): List<ModuleChunk> {
        val usesPass = module.motionWidth > 0 && options.motionMode == MotionMode.PASS
        val kind = if (module.motionWidth > 0 && !usesPass) MeshKind.MOTION else MeshKind.INSTANCED
        val block = module.datablock?.let(description.datablocks::getOrNull)
        val geo = block?.let(meshBuilder::resolveGeometry)
        val passMaterial = if (usesPass && geo != null) resolvePassMaterial(geo.parts) else null
        val chunks = if (geo == null || (usesPass && passMaterial == null)) {
            emptyList()
        } else {
            (0 until module.count step chunkRows).mapNotNull { start ->
                val rows = minOf(chunkRows, module.count - start)
                val capacityRows = if (module.motionWidth == 0 && module.capacity <= chunkRows) {
                    module.capacity
                } else {
                    rows
                }
                val texture = if (module.motionWidth > 0) {
                    materials.instanceUploader.buildInstanceTexture(capacityRows, module.motionWidth)
                } else {
                    materials.instanceUploader.buildInstanceTexture(capacityRows)
                }
                val pass = passMaterial?.let { material ->
                    MotionPass(
                        engine = engine,
                        material = material,
                        table = texture,
                        rows = capacityRows,
                    ).also(motionPasses::add)
                }
                val transforms = pass?.output ?: texture
                val drawables = geo.parts.mapNotNull { part ->
                    val id = part.materialId?.takeIf { candidate -> candidate !in options.skippedMaterials }
                        ?: return@mapNotNull null
                    materials.instantiate(
                        id = id,
                        kind = kind,
                        instanceTransforms = transforms,
                        instanceSampler = instanceSampler,
                    )?.let { instance ->
                        Drawable(
                            part = part,
                            materialId = id,
                            instance = instance,
                        )
                    }
                }
                if (drawables.isEmpty()) {
                    pass?.let(::destroyPass)
                    materials.instanceUploader.releaseTexture(texture)
                    return@mapNotNull null
                }
                ModuleChunk(
                    entity = meshBuilder.buildRenderable(drawables, rows),
                    rows = rows,
                    capacityRows = capacityRows,
                    texture = texture,
                    drawables = drawables,
                    pass = pass,
                )
            }
        }
        if (chunks.isEmpty()) {
            val message = "generator module datablock=${module.datablock} count=${module.count} has nothing to draw"
            logger.warn(LOG_TAG, message)
        }
        module.attachChunks(chunks)
        chunks.forEach { chunk -> nodeState.setWorld(chunk.entity, node) }
        return chunks
    }

    fun applyGenerators(
        generators: List<GeneratorFrame>,
        data: ByteBuffer,
        isVisibilityPass: Boolean,
        isDeferring: Boolean,
    ) {
        generators.forEachIndexed { index, generator ->
            if (index == moduleSlots.size) moduleSlots += ArrayList<ModuleInstances?>()
            val slots = moduleSlots[index]
            generator.modules.forEachIndexed { slot, module ->
                if (slot == slots.size) slots += null
                slots[slot] = updateModule(
                    generator = generator,
                    module = module,
                    existing = slots[slot],
                    data = data,
                    isVisibilityPass = isVisibilityPass,
                    isDeferring = isDeferring,
                )
            }
            while (slots.size > generator.modules.size) {
                slots.removeAt(slots.lastIndex)?.let(::destroyModule)
            }
        }
        while (moduleSlots.size > generators.size) {
            moduleSlots.removeAt(moduleSlots.lastIndex).forEach { module -> module?.let(::destroyModule) }
        }
    }

    override fun close() {
        moduleSlots.forEach { slots -> slots.forEach { module -> module?.let(::destroyModule) } }
        moduleSlots.clear()
    }

    private companion object {
        const val LOG_TAG = "SceneKitModule"
        const val MAX_INSTANCE_ROWS = 16384
        const val MIN_MODULE_CAPACITY = 32
        const val GROWTH_NUMERATOR = 3
        const val GROWTH_DENOMINATOR = 2
        const val TEXEL_BYTES = 16
        const val ROW_LONGS = 8
        const val BASIS_LONGS = 6
        const val BASIS_RETRY_FRAMES = 120
    }
}
