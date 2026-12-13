package com.flipperdevices.scenekit.core.runtime

import com.flipperdevices.scenekit.core.filament.SceneEngine
import com.flipperdevices.scenekit.core.filament.SceneTarget
import com.flipperdevices.scenekit.core.filament.ensureFilamentNatives
import com.flipperdevices.scenekit.core.filament.formatPipelineCacheStats
import com.flipperdevices.scenekit.core.folder.SceneFolder
import com.flipperdevices.scenekit.core.model.SceneRuntimeConfig
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import com.flipperdevices.scenekit.core.stats.formatNanosAsMillis
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.completeWith
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.withContext

public class SceneKitRuntime(
    private val config: SceneRuntimeConfig = SceneRuntimeConfig.DEFAULT,
) : AutoCloseable {
    private val lane = RenderLane("scenekit-render")
    private val loadPermits = Semaphore(config.concurrentLoads.coerceAtLeast(1))
    private val engineReady = CompletableDeferred<SceneEngine>()
    private var createdEngine: SceneEngine? = null

    init {
        lane.post {
            val started = System.nanoTime()
            var nativesLoaded = started
            val created = runCatching {
                ensureFilamentNatives()
                nativesLoaded = System.nanoTime()
                SceneEngine(config)
            }
            val built = System.nanoTime()
            createdEngine = created.getOrNull()
            engineReady.completeWith(created)
            if (created.isSuccess) {
                println(
                    "SceneKitEngine natives=${formatNanosAsMillis(nativesLoaded - started)}ms " +
                        "engine=${formatNanosAsMillis(built - nativesLoaded)}ms backend=${config.backend} ${formatPipelineCacheStats()}",
                )
            }
        }
    }

    public suspend fun openScene(folder: SceneFolder): SceneKitScene {
        val requested = System.nanoTime()
        val sceneEngine = engineReady.await()
        val engineReadyAt = System.nanoTime()
        loadPermits.acquire()
        val permitted = System.nanoTime()
        var opened: SceneKitScene? = null
        try {
            val scene = withContext(lane.dispatcher) {
                SceneKitScene(SceneTarget(sceneEngine, lane), lane, folder).also { created ->
                    opened = created
                    created.loading.invokeOnCompletion { loadPermits.release() }
                }
            }
            val openedNanos = System.nanoTime()
            scene.runOnLaneEvenClosed {
                scene.target.timing.markOpened(openedNanos)
                scene.target.timing.markQueued(engineWait = engineReadyAt - requested, permitWait = permitted - engineReadyAt)
            }
            return scene
        } catch (t: Throwable) {
            val scene = opened
            if (scene == null) loadPermits.release() else scene.close()
            throw t
        }
    }

    public suspend fun loadScene(folder: SceneFolder): SceneKitScene {
        val scene = openScene(folder)
        try {
            scene.awaitLoaded()
        } catch (t: Throwable) {
            scene.close()
            throw t
        }
        return scene
    }

    override fun close() {
        lane.post {
            createdEngine?.close()
            createdEngine = null
            lane.close()
        }
    }
}
