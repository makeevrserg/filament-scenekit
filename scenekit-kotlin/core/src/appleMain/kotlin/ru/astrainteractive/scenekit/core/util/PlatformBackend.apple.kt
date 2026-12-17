package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.SceneBackend
import ru.astrainteractive.scenekit.core.model.SceneRuntimeConfig

internal actual fun selectPlatformBackend(): SceneBackend = SceneBackend.Metal

internal actual fun selectDefaultFilamentWorkers(): Int = SceneRuntimeConfig.FILAMENT_DEFAULT_WORKERS
