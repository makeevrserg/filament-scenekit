package ru.astrainteractive.scenekit.core.filament

internal sealed interface EngineState {
    data object Loading : EngineState

    data class Ready(val engine: SceneEngine) : EngineState

    data class Failed(val error: Throwable) : EngineState

    data object Closed : EngineState
}
