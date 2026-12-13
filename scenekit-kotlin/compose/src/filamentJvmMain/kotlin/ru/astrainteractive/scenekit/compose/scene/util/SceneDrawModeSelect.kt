package ru.astrainteractive.scenekit.compose.scene.util

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import ru.astrainteractive.scenekit.compose.scene.model.SceneDrawMode
import ru.astrainteractive.scenekit.core.filament.SceneKitScene

internal fun observeSceneHidden(scene: SceneKitScene): Flow<Boolean> {
    return combine(
        scene.isVisible,
        scene.renderSettings,
    ) { isVisible, settings ->
        settings.renderOnlyVisible && !isVisible
    }
}

internal fun selectDrawMode(
    isPlaying: Boolean,
    isFrameShown: Boolean,
    failure: Throwable?,
    isClosed: Boolean,
    isHidden: Boolean,
): SceneDrawMode {
    val canDraw = failure == null && !isClosed
    val isWaitingForFirstFrame = canDraw && !isFrameShown
    return when {
        canDraw && isHidden -> SceneDrawMode.IDLE
        isPlaying || isWaitingForFirstFrame -> SceneDrawMode.EVERY_FRAME
        else -> SceneDrawMode.SETTLE
    }
}
