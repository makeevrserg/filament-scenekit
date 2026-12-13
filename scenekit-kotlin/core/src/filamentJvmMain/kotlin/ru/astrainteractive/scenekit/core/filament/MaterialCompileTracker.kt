package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import ru.astrainteractive.scenekit.core.material.model.CompileVariants
import ru.astrainteractive.scenekit.core.material.model.MeshKind
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import java.util.concurrent.Executor
import kotlin.time.ComparableTimeMark
import kotlin.time.TimeSource

internal class MaterialCompileTracker(
    private val compileVariants: CompileVariants,
    private val compileScope: CoroutineScope,
    private val timing: LoadTiming,
) {
    private val runInline = Executor(Runnable::run)
    private var drawnCount = 0
    private var drawnLastAt: ComparableTimeMark? = null
    private var allCount = 1
    private var allLastAt: ComparableTimeMark? = null
    private var loadedAt: ComparableTimeMark? = null
    private var isTrackingCompiles = true

    private fun reportCompiles() {
        val loaded = loadedAt ?: return
        if (drawnCount == 0) {
            timing.recordMilestone(LoadMilestone.DRAWN_COMPILED, drawnLastAt ?: loaded)
        }
        if (allCount == 0) {
            timing.recordMilestone(LoadMilestone.ALL_COMPILED, allLastAt ?: loaded)
        }
    }

    private fun scheduleCompile(
        material: Material,
        priority: CompilerPriorityQueue,
        variants: Int,
    ) {
        if (!isTrackingCompiles) {
            material.compile(
                priority,
                variants,
                null,
                null,
            )
            return
        }
        allCount++
        if (priority == CompilerPriorityQueue.HIGH) drawnCount++
        material.compile(
            priority,
            variants,
            runInline,
        ) {
            val compiledAt = TimeSource.Monotonic.markNow()
            compileScope.launch {
                allCount--
                allLastAt = allLastAt?.let { previous -> maxOf(compiledAt, previous) } ?: compiledAt
                if (priority == CompilerPriorityQueue.HIGH) {
                    drawnCount--
                    drawnLastAt = drawnLastAt?.let { previous -> maxOf(compiledAt, previous) } ?: compiledAt
                }
                reportCompiles()
            }
        }
    }

    fun compileMaterial(
        material: Material,
        kind: MeshKind,
        priority: CompilerPriorityQueue,
    ) {
        if (priority == CompilerPriorityQueue.LOW) {
            scheduleCompile(
                material = material,
                priority = CompilerPriorityQueue.LOW,
                variants = compileVariants.scene,
            )
            return
        }
        val hasOwnDepthPrograms = kind == MeshKind.INSTANCED || kind == MeshKind.FLOW || kind == MeshKind.MOTION
        val firstFrameDepth = compileVariants.firstFrameDepth
        if (hasOwnDepthPrograms && firstFrameDepth != null) {
            scheduleCompile(
                material = material,
                priority = CompilerPriorityQueue.HIGH,
                variants = firstFrameDepth,
            )
        }
        val isUnlit = material.shading == Material.Shading.UNLIT
        val applicable = if (isUnlit) Material.UserVariantFilterBit.FOG else Material.UserVariantFilterBit.ALL
        val constants = compileVariants.firstFrameConstants and applicable
        CONSTANT_VARIANTS
            .filter { bit -> constants and bit != 0 }
            .map { bit -> compileVariants.scene and bit.inv() }
            .forEach { variants ->
                scheduleCompile(
                    material = material,
                    priority = CompilerPriorityQueue.LOW,
                    variants = variants,
                )
            }
        scheduleCompile(
            material = material,
            priority = CompilerPriorityQueue.HIGH,
            variants = compileVariants.firstFrame,
        )
        if (compileVariants.firstFrame != compileVariants.scene) {
            scheduleCompile(
                material = material,
                priority = CompilerPriorityQueue.LOW,
                variants = compileVariants.scene,
            )
        }
    }

    fun finishLoading(hasDeferredWork: Boolean) {
        loadedAt = TimeSource.Monotonic.markNow()
        if (hasDeferredWork) {
            reportCompiles()
        } else {
            finishDeferredLoading()
        }
    }

    fun finishDeferredLoading() {
        isTrackingCompiles = false
        allCount--
        reportCompiles()
    }

    private companion object {
        val CONSTANT_VARIANTS = listOf(
            Material.UserVariantFilterBit.DIRECTIONAL_LIGHTING,
            Material.UserVariantFilterBit.DYNAMIC_LIGHTING,
            Material.UserVariantFilterBit.FOG,
        )
    }
}
