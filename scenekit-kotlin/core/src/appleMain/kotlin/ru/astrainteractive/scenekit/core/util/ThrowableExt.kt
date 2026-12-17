package ru.astrainteractive.scenekit.core.util

import okio.IOException
import ru.astrainteractive.scenekit.core.model.SceneError
import ru.astrainteractive.scenekit.core.model.SceneLoadError
import ru.astrainteractive.scenekit.core.model.SceneParseError
import ru.astrainteractive.scenekit.core.model.SceneUnknownError
import uniffi.sk_ffi.SkException

internal fun Throwable.toSceneLoadError(sceneName: String): SceneError {
    return when (this) {
        is SceneError -> this
        is SkException -> SceneLoadError("Scene core rejected $sceneName: $message", this)
        is IOException -> SceneParseError("Could not read $sceneName: $message", this)
        else -> SceneUnknownError("Could not load $sceneName: $message", this)
    }
}
