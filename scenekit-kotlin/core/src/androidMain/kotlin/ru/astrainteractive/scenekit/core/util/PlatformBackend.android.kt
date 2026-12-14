package ru.astrainteractive.scenekit.core.util

import ru.astrainteractive.scenekit.core.model.SceneBackend

private const val MIN_ANDROID_FILAMENT_WORKERS = 2
private const val MAX_ANDROID_FILAMENT_WORKERS = 4

internal actual fun selectPlatformBackend(): SceneBackend = SceneBackend.OpenGl

internal actual fun selectDefaultFilamentWorkers(): Int {
    val cores = Runtime.getRuntime().availableProcessors()
    return (cores / 2).coerceIn(MIN_ANDROID_FILAMENT_WORKERS, MAX_ANDROID_FILAMENT_WORKERS)
}
