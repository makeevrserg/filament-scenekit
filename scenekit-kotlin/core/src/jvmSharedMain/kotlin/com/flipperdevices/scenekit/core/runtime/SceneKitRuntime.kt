package com.flipperdevices.scenekit.core.runtime

import com.flipperdevices.scenekit.core.filament.SceneTarget
import com.flipperdevices.scenekit.core.filament.ensureFilamentNatives
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.model.SceneRuntimeConfig
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext

public class SceneKitRuntime(
    private val config: SceneRuntimeConfig = SceneRuntimeConfig.forDevice(
        cores = Runtime.getRuntime().availableProcessors(),
        isLowRamDevice = false,
    ),
) : AutoCloseable {
    private val lanes = List(config.renderThreads.coerceAtLeast(1)) { index -> RenderLane("scenekit-render-$index") }
    private val loadPermits = Semaphore(config.concurrentLoads.coerceAtLeast(1))

    public suspend fun loadScene(folder: SceneFolder): SceneKitScene = loadPermits.withPermit {
        val lane = lanes.minBy { candidate -> candidate.sceneCount.value }
        lane.retain()
        val target = runCatching { withContext(lane.dispatcher + NonCancellable) { buildTarget(folder, lane) } }
            .onFailure { lane.release() }
            .getOrThrow()
        val scene = SceneKitScene(target, lane)
        runCatching { currentCoroutineContext().ensureActive() }
            .onFailure { scene.close() }
            .getOrThrow()
        scene
    }

    private fun buildTarget(folder: SceneFolder, lane: RenderLane): SceneTarget {
        ensureFilamentNatives()
        return SceneTarget(folder, config, lane)
    }

    override fun close() {
        lanes.forEach(RenderLane::close)
    }
}
