package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

internal class SceneSharedHandoffState<T : Any> {
    private var lastLiveSlot: T? = null
    private var isRetentionExpired: Boolean by mutableStateOf(false)

    fun resolveEffective(
        active: T?,
        allowRetention: Boolean,
        isRetainable: (T) -> Boolean,
    ): T? {
        if (active != null) return active
        if (!allowRetention || isRetentionExpired) return null
        val candidate = lastLiveSlot ?: return null
        return candidate.takeIf(isRetainable)
    }

    fun commit(
        active: T?,
        isRetainable: (T) -> Boolean,
    ) {
        if (active != null) {
            lastLiveSlot = active.takeIf(isRetainable)
            isRetentionExpired = false
        }
    }

    fun expire() {
        lastLiveSlot = null
        isRetentionExpired = true
    }
}
