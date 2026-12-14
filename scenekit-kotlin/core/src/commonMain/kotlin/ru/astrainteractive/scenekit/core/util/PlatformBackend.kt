package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.SceneBackend

internal expect fun selectPlatformBackend(): SceneBackend

internal expect fun selectDefaultFilamentWorkers(): Int
