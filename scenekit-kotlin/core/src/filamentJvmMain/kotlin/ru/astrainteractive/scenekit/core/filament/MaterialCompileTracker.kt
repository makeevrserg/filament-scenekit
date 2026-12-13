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
    private var progress = CompileProgress.INITIAL

    private fun reportCompiles() {
        val current = progress
        val loaded = current.loadedAt ?: return
        if (current.drawnRemaining == 0) {
            timing.recordMilestone(LoadMilestone.DRAWN_COMPILED, current.drawnLastAt ?: loaded)
        }
        if (current.allRemaining == 0) {
            timing.recordMilestone(LoadMilestone.ALL_COMPILED, current.allLastAt ?: loaded)
        }
    }

    private fun scheduleCompile(
        material: Material,
        priority: CompilerPriorityQueue,
        variants: Int,
    ) {
        if (!progress.isTracking) {
            material.compile(
                priority,
                variants,
                null,
                null,
            )
            return
        }
        val isHighPriority = priority == CompilerPriorityQueue.HIGH
        progress = progress.copy(
            allRemaining = progress.allRemaining + 1,
            drawnRemaining = if (isHighPriority) progress.drawnRemaining + 1 else progress.drawnRemaining,
        )
        material.compile(
            priority,
            variants,
            runInline,
        ) {
            val compiledAt = TimeSource.Monotonic.markNow()
            compileScope.launch {
                val current = progress
                val nextAllLastAt = current.allLastAt?.let { previous -> maxOf(compiledAt, previous) } ?: compiledAt
                val nextDrawnRemaining = if (isHighPriority) current.drawnRemaining - 1 else current.drawnRemaining
                val nextDrawnLastAt = if (isHighPriority) {
                    current.drawnLastAt?.let { previous -> maxOf(compiledAt, previous) } ?: compiledAt
                } else {
                    current.drawnLastAt
                }
                progress = current.copy(
                    allRemaining = current.allRemaining - 1,
                    allLastAt = nextAllLastAt,
                    drawnRemaining = nextDrawnRemaining,
                    drawnLastAt = nextDrawnLastAt,
                )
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
        progress = progress.copy(loadedAt = TimeSource.Monotonic.markNow())
        if (hasDeferredWork) {
            reportCompiles()
        } else {
            finishDeferredLoading()
        }
    }

    fun finishDeferredLoading() {
        progress = progress.copy(
            isTracking = false,
            allRemaining = progress.allRemaining - 1,
        )
        reportCompiles()
    }

    private data class CompileProgress(
        val drawnRemaining: Int,
        val drawnLastAt: ComparableTimeMark?,
        val allRemaining: Int,
        val allLastAt: ComparableTimeMark?,
        val loadedAt: ComparableTimeMark?,
        val isTracking: Boolean,
    ) {
        companion object {
            val INITIAL = CompileProgress(
                drawnRemaining = 0,
                drawnLastAt = null,
                allRemaining = 1,
                allLastAt = null,
                loadedAt = null,
                isTracking = true,
            )
        }
    }

    private companion object {
        val CONSTANT_VARIANTS = listOf(
            Material.UserVariantFilterBit.DIRECTIONAL_LIGHTING,
            Material.UserVariantFilterBit.DYNAMIC_LIGHTING,
            Material.UserVariantFilterBit.FOG,
        )
    }
}
