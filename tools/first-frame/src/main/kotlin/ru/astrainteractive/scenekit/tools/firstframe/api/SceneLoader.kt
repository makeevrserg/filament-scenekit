package ru.astrainteractive.scenekit.tools.firstframe.api

import okio.Path

internal interface SceneLoader {
    suspend fun loadScene(scenePath: Path): Result<LoadedScene>
}
