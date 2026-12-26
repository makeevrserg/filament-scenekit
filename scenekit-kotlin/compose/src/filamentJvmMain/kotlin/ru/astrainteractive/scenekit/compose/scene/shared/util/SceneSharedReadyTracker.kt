package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

internal class SceneSharedReadyTracker {
    var confirmedReadyScene: Any? by mutableStateOf(null)
        private set

    fun resolveReadyScene(
        effectiveScene: Any?,
        attachedScene: Any?,
        isEffectiveFrameShown: Boolean,
    ): Any? {
        if (effectiveScene == null) return null
        if (effectiveScene === confirmedReadyScene) return effectiveScene
        val isNewlyReady = attachedScene === effectiveScene && isEffectiveFrameShown
        return if (isNewlyReady) effectiveScene else null
    }

    fun commit(readyScene: Any?) {
        if (confirmedReadyScene !== readyScene) confirmedReadyScene = readyScene
    }
}
