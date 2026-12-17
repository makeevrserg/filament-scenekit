package ru.astrainteractive.scenekit.core.di

import okio.FileSystem
import okio.Path.Companion.toPath
import ru.astrainteractive.scenekit.core.annotation.SceneKitPlatformApi
import ru.astrainteractive.scenekit.core.filament.LaneThread
import ru.astrainteractive.scenekit.core.filament.MaterialLibrary
import ru.astrainteractive.scenekit.core.filament.MaterialTextures
import ru.astrainteractive.scenekit.core.filament.MetalSceneTarget
import ru.astrainteractive.scenekit.core.filament.RenderLane
import ru.astrainteractive.scenekit.core.filament.SceneCore
import ru.astrainteractive.scenekit.core.filament.SceneGeometryStore
import ru.astrainteractive.scenekit.core.filament.SceneKitRuntime
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.filament.SceneLook
import ru.astrainteractive.scenekit.core.filament.SceneMeshBuilder
import ru.astrainteractive.scenekit.core.filament.SceneNodeState
import ru.astrainteractive.scenekit.core.filament.ScenePropertyRouter
import ru.astrainteractive.scenekit.core.filament.SceneRenderer
import ru.astrainteractive.scenekit.core.filament.SceneStage
import ru.astrainteractive.scenekit.core.filament.loadSceneCore
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.util.toSceneLoadError

public class SceneKitModule {
    private val lane = RenderLane(LaneThread(RENDER_THREAD_NAME))
    private val runtime = SceneKitRuntime()
    private val lookFactory = SceneLook.Factory(::SceneLook)
    private val materialsFactory = MaterialLibrary.Factory { engine, folder, paramsRoot, compileVariants, description ->
        MaterialLibrary(
            engine = engine,
            runtime = runtime,
            folder = folder,
            paramsRoot = paramsRoot,
            compileVariants = compileVariants,
            textures = MaterialTextures(
                engine = engine,
                runtime = runtime,
                folder = folder,
                description = description,
            ),
        )
    }
    private val geometryFactory = SceneGeometryStore.Factory(::SceneGeometryStore)
    private val routerFactory = ScenePropertyRouter.Factory(::ScenePropertyRouter)
    private val nodeStateFactory = SceneNodeState.Factory(::SceneNodeState)
    private val meshBuilderFactory = SceneMeshBuilder.Factory {
            engine,
            stage,
            description,
            castsShadows,
            folder,
            materials,
            router,
            nodeState,
        ->
        SceneMeshBuilder(
            engine = engine,
            stage = stage,
            description = description,
            castsShadows = castsShadows,
            materials = materials,
            geometry = geometryFactory.invoke(engine, folder),
            router = router,
            nodeState = nodeState,
        )
    }
    private val coreFactory = SceneCore.Factory { path ->
        val folder = runCatching { SceneFolder(FileSystem.SYSTEM, path.toPath()) }
            .getOrElse { t -> return@Factory Result.failure(t.toSceneLoadError(path)) }
        val loaded = loadSceneCore(folder).getOrElse { t -> return@Factory Result.failure(t) }
        val stage = SceneStage(runtime.engine)
        runCatching {
            SceneRenderer(
                stage = stage,
                folder = folder,
                loaded = loaded,
                lookFactory = lookFactory,
                materialsFactory = materialsFactory,
                routerFactory = routerFactory,
                nodeStateFactory = nodeStateFactory,
                meshBuilderFactory = meshBuilderFactory,
            )
        }.fold(
            onSuccess = { renderer -> Result.success(SceneCore(stage = stage, renderer = renderer)) },
            onFailure = { t ->
                stage.close()
                loaded.core.close()
                Result.failure(t.toSceneLoadError(folder.name))
            },
        )
    }

    @SceneKitPlatformApi
    public val sceneFactory: SceneKitScene.Factory = SceneKitScene.Factory { path ->
        SceneKitScene(
            path = path,
            lane = lane,
            coreFactory = coreFactory,
        )
    }

    @SceneKitPlatformApi
    public val targetFactory: MetalSceneTarget.Factory = MetalSceneTarget.Factory { layer ->
        MetalSceneTarget(
            layer = layer,
            lane = lane,
            runtime = runtime,
        )
    }

    private companion object {
        const val RENDER_THREAD_NAME = "scenekit-render"
    }
}
