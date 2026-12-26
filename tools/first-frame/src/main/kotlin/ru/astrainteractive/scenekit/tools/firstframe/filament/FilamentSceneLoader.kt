package ru.astrainteractive.scenekit.tools.firstframe.filament

import kotlinx.coroutines.CancellationException
import okio.FileNotFoundException
import okio.FileSystem
import okio.IOException
import okio.Path
import ru.astrainteractive.scenekit.core.filament.SceneKitRuntime
import ru.astrainteractive.scenekit.core.folder.okio.SceneFolder
import ru.astrainteractive.scenekit.core.model.SceneError
import ru.astrainteractive.scenekit.tools.firstframe.api.LoadedScene
import ru.astrainteractive.scenekit.tools.firstframe.api.SceneLoader
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameLoadError
import ru.astrainteractive.scenekit.tools.firstframe.model.FirstFrameUnknownError
import kotlin.Result.Companion.success

internal class FilamentSceneLoader(
    private val runtime: SceneKitRuntime,
    private val fileSystem: FileSystem
) : SceneLoader {
    override suspend fun loadScene(scenePath: Path): Result<LoadedScene> {
        return runCatching { FilamentLoadedScene(runtime.loadScene(SceneFolder(fileSystem, scenePath))) }
            .onFailure { t -> if (t is CancellationException) throw t }
            .fold(
                onSuccess = ::success,
                onFailure = { t ->
                    val error = when (t) {
                        is FileNotFoundException -> FirstFrameLoadError("Scene file not found: $scenePath", t)
                        is IOException -> FirstFrameLoadError("Could not read $scenePath: ${t.message}", t)
                        is SceneError -> FirstFrameLoadError("Could not load $scenePath: ${t.message}", t)
                        else -> FirstFrameUnknownError("Could not load $scenePath: $t", t)
                    }
                    Result.failure(error)
                }
            )
    }
}
