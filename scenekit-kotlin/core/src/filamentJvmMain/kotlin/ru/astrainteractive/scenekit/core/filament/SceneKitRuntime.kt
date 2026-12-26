package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.job
import kotlinx.coroutines.joinAll
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.model.SceneRenderError
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig
import ru.astrainteractive.scenekit.core.pacing.model.LoadMilestone
import ru.astrainteractive.scenekit.core.pacing.util.formatMillis
import kotlin.time.TimeSource

public class SceneKitRuntime internal constructor(
    private val config: SceneRuntimeConfig,
    private val lane: RenderLane,
    private val engineFactory: SceneEngine.Factory,
    private val sceneFactory: SceneKitScene.Factory,
    private val steppedSceneFactory: SteppedScene.Factory,
    private val logger: SceneLogger,
) : AutoCloseable {
    private val loadPermits = Semaphore(config.concurrentLoads.coerceAtLeast(1))
    private val engineState = MutableStateFlow<EngineState>(EngineState.Loading)
    private val steppedOpenings = HashSet<Job>()
    private val steppedScenes = HashSet<SteppedScene>()
    private val closing = lane.laneScope.async(start = CoroutineStart.LAZY) { closeOnLane() }
    private var createdEngine: SceneEngine? = null

    private suspend fun closeOnLane() {
        try {
            steppedOpenings.toList().joinAll()
            steppedScenes.forEach(SteppedScene::closeOnLane)
            steppedScenes.clear()
        } finally {
            createdEngine?.close()
            createdEngine = null
        }
    }

    private suspend fun awaitEngine(): SceneEngine {
        val readyState = engineState.first { state -> state !is EngineState.Loading }
        return when (readyState) {
            is EngineState.Ready -> readyState.engine
            is EngineState.Failed -> throw readyState.error
            EngineState.Closed -> throw SceneRenderError("SceneKitRuntime is closed", null)
            EngineState.Loading -> error("Engine state remained loading")
        }
    }

    public suspend fun openScene(folder: SceneFolder): SceneKitScene {
        val requested = TimeSource.Monotonic.markNow()
        val sceneEngine = awaitEngine()
        val engineReadyAt = TimeSource.Monotonic.markNow()
        loadPermits.acquire()
        val permitted = TimeSource.Monotonic.markNow()
        var opened: SceneKitScene? = null
        try {
            val scene = withContext(lane.dispatcher) {
                if (createdEngine == null) throw SceneRenderError("SceneKitRuntime is closed", null)
                val created = sceneFactory.invoke(sceneEngine, folder)
                opened = created
                created.driver.loading.invokeOnCompletion { loadPermits.release() }
                created
            }
            val openedAt = TimeSource.Monotonic.markNow()
            scene.driver.executor.runOnLaneEvenClosed {
                scene.target.timing.recordMilestone(LoadMilestone.OPENED, openedAt)
                scene.target.timing.recordQueueWaits(
                    engineWait = engineReadyAt - requested,
                    permitWait = permitted - engineReadyAt,
                )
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
            scene.driver.loading.join()
            scene.failure.value?.let { t -> throw t }
            check(scene.isLoaded.value) { "The scene load stopped before the scene was built" }
        } catch (t: Throwable) {
            scene.close()
            throw t
        }
        return scene
    }

    public suspend fun openSteppedScene(folder: SceneFolder): SteppedScene {
        val sceneEngine = awaitEngine()
        return loadPermits.withPermit {
            withContext(lane.dispatcher) {
                if (engineState.value is EngineState.Closed) {
                    throw SceneRenderError("SceneKitRuntime is closed", null)
                }
                val opening = coroutineContext.job
                steppedOpenings.add(opening)
                try {
                    val scene = steppedSceneFactory.invoke(sceneEngine, folder)
                    steppedScenes.removeAll(SteppedScene::isClosed)
                    steppedScenes.add(scene)
                    scene
                } finally {
                    steppedOpenings.remove(opening)
                }
            }
        }
    }

    public suspend fun shutDown() {
        engineState.value = EngineState.Closed
        withContext(NonCancellable) { closing.await() }
    }

    override fun close() {
        engineState.value = EngineState.Closed
        closing.start()
    }

    init {
        closing.invokeOnCompletion { error ->
            if (error != null) logger.warn(LOG_TAG, "the runtime did not close cleanly", error)
            lane.close()
        }
        lane.post {
            if (engineState.value is EngineState.Closed) return@post
            val started = TimeSource.Monotonic.markNow()
            try {
                ensureFilamentNatives()
                val nativesLoaded = TimeSource.Monotonic.markNow()
                val engine = engineFactory.invoke()
                val built = TimeSource.Monotonic.markNow()
                if (!engineState.compareAndSet(EngineState.Loading, EngineState.Ready(engine))) {
                    engine.close()
                    return@post
                }
                createdEngine = engine
                val nativesMillis = nativesLoaded.minus(started).formatMillis()
                val engineMillis = built.minus(nativesLoaded).formatMillis()
                val message = "natives=${nativesMillis}ms engine=${engineMillis}ms " +
                    "backend=${config.backend} ${engine.formatPipelineCacheStats()}"
                logger.info(LOG_TAG, message)
            } catch (t: Throwable) {
                engineState.compareAndSet(EngineState.Loading, EngineState.Failed(t))
            }
        }
    }

    private companion object {
        const val LOG_TAG = "SceneKitEngine"
    }
}
