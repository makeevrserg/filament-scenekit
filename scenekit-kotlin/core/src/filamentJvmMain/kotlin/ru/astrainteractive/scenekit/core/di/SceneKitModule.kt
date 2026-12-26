package ru.astrainteractive.scenekit.core.di

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.job
import ru.astrainteractive.scenekit.core.filament.LaneThread
import ru.astrainteractive.scenekit.core.filament.PreloadedCoreHandle
import ru.astrainteractive.scenekit.core.filament.RenderLane
import ru.astrainteractive.scenekit.core.filament.RenderSettingsApplier
import ru.astrainteractive.scenekit.core.filament.SceneCapturer
import ru.astrainteractive.scenekit.core.filament.SceneCoreLoader
import ru.astrainteractive.scenekit.core.filament.SceneEngine
import ru.astrainteractive.scenekit.core.filament.SceneFrameDriver
import ru.astrainteractive.scenekit.core.filament.SceneFrameReader
import ru.astrainteractive.scenekit.core.filament.SceneKitRuntime
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.filament.SceneLaneExecutor
import ru.astrainteractive.scenekit.core.filament.SceneRenderer
import ru.astrainteractive.scenekit.core.filament.SceneStage
import ru.astrainteractive.scenekit.core.filament.SceneTarget
import ru.astrainteractive.scenekit.core.filament.SteppedScene
import ru.astrainteractive.scenekit.core.filament.loadSceneCore
import ru.astrainteractive.scenekit.core.image.decoder.PlatformImageDecoder
import ru.astrainteractive.scenekit.core.log.api.SceneLogger
import ru.astrainteractive.scenekit.core.log.logger.PlatformSceneLogger
import ru.astrainteractive.scenekit.core.manifest.model.RenderOptions
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig
import ru.astrainteractive.scenekit.core.pacing.memory.FramePacer
import ru.astrainteractive.scenekit.core.pacing.memory.FrameStatsCollector
import ru.astrainteractive.scenekit.core.pacing.memory.LoadTiming
import ru.astrainteractive.scenekit.core.util.buildDefaultSceneRuntimeConfig
import kotlin.time.TimeSource

public class SceneKitModule(
    config: SceneRuntimeConfig? = null,
    logger: SceneLogger? = null,
) {
    private val resolvedConfig: SceneRuntimeConfig = config ?: buildDefaultSceneRuntimeConfig()
    private val resolvedLogger: SceneLogger = logger ?: PlatformSceneLogger()
    private val lane = RenderLane(LaneThread(RENDER_THREAD_NAME))
    private val loadDispatcher = Dispatchers.IO.limitedParallelism(LOAD_PARALLELISM)
    private val imageDecoder = PlatformImageDecoder()
    private val settingsApplierFactory = RenderSettingsApplier.Factory(::RenderSettingsApplier)
    private val engineFactory = SceneEngine.Factory { SceneEngine(resolvedConfig, lane, resolvedLogger) }
    private val coreLoader = SceneCoreLoader { folder, loadJob, timing ->
        loadSceneCore(
            folder = folder,
            loadJob = loadJob,
            timing = timing,
            loadDispatcher = loadDispatcher,
            options = RenderOptions.EMPTY,
            logger = resolvedLogger,
        )
    }
    private val capturerFactory = SceneCapturer.Factory { stage ->
        SceneCapturer(
            stage = stage,
            lane = lane,
            copyDispatcher = loadDispatcher,
            logger = resolvedLogger,
        )
    }

    private val rendererFactory = SceneRenderer.Factory { stage, folder, loadJob, timing, preloadedCore ->
        val loadedCore = preloadedCore.awaitAndTakeOwnership()
        try {
            loadJob.ensureActive()
            SceneRenderer(
                stage = stage,
                folder = folder,
                loadedCore = loadedCore,
                decoder = imageDecoder,
                compileScope = lane.laneScope,
                loadDispatcher = loadDispatcher,
                timing = timing,
                options = RenderOptions.EMPTY,
                logger = resolvedLogger,
            )
        } catch (t: Throwable) {
            loadedCore.core.close()
            folder.releaseCache()
            throw t
        }
    }
    private val sceneFactory = SceneKitScene.Factory { engine, folder, timing, preloadedCore ->
        val frameStats = FrameStatsCollector(resolvedLogger)
        val target = SceneTarget(
            sceneEngine = engine,
            lane = lane,
            timing = timing,
            frameStats = frameStats,
            settingsApplierFactory = settingsApplierFactory,
            rendererFactory = rendererFactory,
            logger = resolvedLogger,
        )
        val executor = SceneLaneExecutor(lane)
        val driver = SceneFrameDriver(
            target = target,
            executor = executor,
            folder = folder,
            preloadedCore = preloadedCore,
            pacer = FramePacer(),
            logger = resolvedLogger,
        )
        SceneKitScene(
            driver = driver,
            capturerFactory = capturerFactory,
            logger = resolvedLogger,
        )
    }

    private val steppedSceneFactory = SteppedScene.Factory { engine, folder ->
        val timing = LoadTiming(
            sceneName = folder.name,
            started = TimeSource.Monotonic.markNow(),
            logger = resolvedLogger,
            cacheStatsProvider = { engine.formatPipelineCacheStats() },
        )
        val stage = SceneStage(
            sceneEngine = engine,
            frameStats = FrameStatsCollector(resolvedLogger),
            settingsApplierFactory = settingsApplierFactory,
            scalesInView = false,
        )
        try {
            val loadJob = currentCoroutineContext().job
            val loadedCore = coreLoader.invoke(
                folder = folder,
                loadJob = loadJob,
                timing = timing,
            )
            val preloadedCore = PreloadedCoreHandle(
                deferred = CompletableDeferred(loadedCore),
                folder = folder,
                logger = resolvedLogger,
            )
            val renderer = rendererFactory.invoke(
                stage = stage,
                folder = folder,
                loadJob = loadJob,
                timing = timing,
                preloadedCore = preloadedCore,
            )
            renderer.build()
            SteppedScene(
                lane = lane,
                stage = stage,
                renderer = renderer,
                frameReader = SceneFrameReader(stage),
            )
        } catch (t: Throwable) {
            folder.releaseCache()
            stage.close()
            throw t
        }
    }

    public val runtime: SceneKitRuntime = SceneKitRuntime(
        config = resolvedConfig,
        lane = lane,
        loadDispatcher = loadDispatcher,
        engineFactory = engineFactory,
        coreLoader = coreLoader,
        sceneFactory = sceneFactory,
        steppedSceneFactory = steppedSceneFactory,
        logger = resolvedLogger,
    )

    private companion object {
        const val RENDER_THREAD_NAME = "scenekit-render"
        const val LOAD_PARALLELISM = 4
    }
}
