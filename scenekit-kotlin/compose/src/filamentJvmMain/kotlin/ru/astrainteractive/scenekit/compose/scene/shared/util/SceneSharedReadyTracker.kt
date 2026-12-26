package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

internal class SceneSharedReadyTracker {
    var confirmedReadyScene: Any? by mutableStateOf(null)
        private set
    private var confirmedReadyGroupKey: Any? by mutableStateOf(null)

    fun resolveReadyScene(
        effectiveScene: Any?,
        attachedScene: Any?,
        isEffectiveFrameShown: Boolean,
        transitionGroupKey: Any? = null,
    ): Any? {
        if (effectiveScene == null || !isEffectiveFrameShown) return null
        if (effectiveScene === confirmedReadyScene) {
            return if (transitionGroupKey == confirmedReadyGroupKey) effectiveScene else null
        }
        return if (attachedScene === effectiveScene) effectiveScene else null
    }

    fun commit(
        readyScene: Any?,
        transitionGroupKey: Any? = null,
    ) {
        val nextGroupKey = if (readyScene != null) transitionGroupKey else null
        if (confirmedReadyScene !== readyScene) confirmedReadyScene = readyScene
        if (confirmedReadyGroupKey != nextGroupKey) confirmedReadyGroupKey = nextGroupKey
    }
}
