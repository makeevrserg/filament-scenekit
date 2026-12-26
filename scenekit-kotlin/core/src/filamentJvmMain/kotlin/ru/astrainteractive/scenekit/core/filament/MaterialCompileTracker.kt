package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine
import com.google.android.filament.Material
import com.google.android.filament.Material.CompilerPriorityQueue
import com.google.android.filament.View
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import ru.astrainteractive.scenekit.core.material.model.CompileVariants
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import java.util.concurrent.Executor
import kotlin.time.ComparableTimeMark
import kotlin.time.TimeSource

internal class MaterialCompileTracker(
    private val engine: Engine,
    private val view: View,
    private val compileVariants: CompileVariants,
    private val compileScope: CoroutineScope,
    private val timing: LoadTiming,
) : AutoCloseable {
    private val runInline = Executor(Runnable::run)
    private val pendingLowCompiles = ArrayList<PendingLowCompile>()
    private var progress = CompileProgress.INITIAL
    private var isLowDispatchEnabled = false
    private var isDeferredFinished = false
    private var isDrawnCompiled = false
    private var isPresented = false
    private var isFlushedAfterPresented = false
    private var isFlushedAfterAllCompiled = false
    private var isClosed = false

    private fun buildCompletionCallback(isHighPriority: Boolean): Runnable {
        return Runnable {
            val compiledAt = TimeSource.Monotonic.markNow()
            compileScope.launch {
                if (isClosed) return@launch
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

    private fun submitCompile(
        request: CompileRequest,
        priority: CompilerPriorityQueue,
        tracked: Boolean,
    ) {
        val executor = if (tracked) runInline else null
        val callback = if (tracked) buildCompletionCallback(priority == CompilerPriorityQueue.HIGH) else null
        if (request.isSsrOnly) {
            request.material.compile(
                priority,
                Material.UserVariantFilterBit.SSR,
                executor,
                callback,
            )
            return
        }
        engine.compileMaterialExact(
            priority = priority,
            material = request.material,
            view = view,
            directionalLighting = request.directional,
            extraDirectionalLights = request.extraDirectional,
            dynamicLighting = request.dynamic,
            shadowReceiver = request.shadowReceiver,
            fallbackVariants = request.fallbackMask,
            executor = executor,
            callback = callback,
        )
    }

    private fun enableLowDispatch() {
        if (isClosed || isLowDispatchEnabled) return
        isLowDispatchEnabled = true
        if (pendingLowCompiles.isEmpty()) return
        val queued = pendingLowCompiles.toList()
        pendingLowCompiles.clear()
        queued.forEach { item ->
            submitCompile(
                request = item.request,
                priority = CompilerPriorityQueue.LOW,
                tracked = item.tracked,
            )
        }
        engine.flush()
    }

    private fun reportCompiles() {
        val current = progress
        val loaded = current.loadedAt ?: return
        if (current.drawnRemaining == 0 && !isDrawnCompiled) {
            isDrawnCompiled = true
            timing.recordMilestone(LoadMilestone.DRAWN_COMPILED, current.drawnLastAt ?: loaded)
            enableLowDispatch()
            if (isPresented && !isFlushedAfterPresented) {
                isFlushedAfterPresented = true
                engine.flushPlatformPipelineCache()
            }
        }
        if (current.allRemaining == 0 && pendingLowCompiles.isEmpty()) {
            if (!isFlushedAfterAllCompiled) {
                isFlushedAfterAllCompiled = true
                engine.flushPlatformPipelineCache()
            }
            timing.recordMilestone(LoadMilestone.ALL_COMPILED, current.allLastAt ?: loaded)
        }
    }

    private fun scheduleHigh(request: CompileRequest) {
        val tracked = progress.isTracking
        if (tracked) {
            progress = progress.copy(
                allRemaining = progress.allRemaining + 1,
                drawnRemaining = progress.drawnRemaining + 1,
            )
        }
        submitCompile(
            request = request,
            priority = CompilerPriorityQueue.HIGH,
            tracked = tracked,
        )
    }

    private fun enqueueLow(request: CompileRequest) {
        val tracked = progress.isTracking
        if (tracked) {
            progress = progress.copy(allRemaining = progress.allRemaining + 1)
        }
        if (isLowDispatchEnabled) {
            submitCompile(
                request = request,
                priority = CompilerPriorityQueue.LOW,
                tracked = tracked,
            )
        } else {
            pendingLowCompiles += PendingLowCompile(request = request, tracked = tracked)
        }
    }

    fun compileMaterial(
        material: Material,
        priority: CompilerPriorityQueue,
    ) {
        if (isClosed) return
        val isLit = material.shading != Material.Shading.UNLIT
        val sceneRequest = CompileRequest(
            material = material,
            directional = compileVariants.sceneDirectional,
            extraDirectional = compileVariants.sceneExtraDirectional,
            dynamic = compileVariants.sceneDynamic,
            shadowReceiver = compileVariants.receivesShadows,
            fallbackMask = compileVariants.fallbackSceneMask,
            isSsrOnly = false,
        )
        if (priority == CompilerPriorityQueue.LOW) {
            enqueueLow(sceneRequest)
            if (compileVariants.hasSsr && isLit) {
                enqueueLow(sceneRequest.copy(isSsrOnly = true))
            }
            return
        }
        val firstRequest = CompileRequest(
            material = material,
            directional = compileVariants.firstDirectional,
            extraDirectional = compileVariants.firstExtraDirectional,
            dynamic = compileVariants.firstDynamic,
            shadowReceiver = compileVariants.receivesShadows,
            fallbackMask = compileVariants.fallbackFirstFrameMask,
            isSsrOnly = false,
        )
        scheduleHigh(firstRequest)
        if (compileVariants.hasSsr && isLit) {
            scheduleHigh(firstRequest.copy(isSsrOnly = true))
        }
        if (compileVariants.hasExtraSceneLighting && isLit) {
            enqueueLow(sceneRequest)
        }
    }

    fun onFirstFramePresented() {
        if (isClosed) return
        isPresented = true
        enableLowDispatch()
        if (isDrawnCompiled && !isFlushedAfterPresented) {
            isFlushedAfterPresented = true
            engine.flushPlatformPipelineCache()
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
        if (isDeferredFinished) return
        isDeferredFinished = true
        progress = progress.copy(
            isTracking = false,
            allRemaining = progress.allRemaining - 1,
        )
        reportCompiles()
    }

    override fun close() {
        isClosed = true
        pendingLowCompiles.clear()
    }

    private data class CompileRequest(
        val material: Material,
        val directional: Boolean,
        val extraDirectional: Boolean,
        val dynamic: Boolean,
        val shadowReceiver: Boolean,
        val fallbackMask: Int,
        val isSsrOnly: Boolean,
    )

    private class PendingLowCompile(
        val request: CompileRequest,
        val tracked: Boolean,
    )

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
}
