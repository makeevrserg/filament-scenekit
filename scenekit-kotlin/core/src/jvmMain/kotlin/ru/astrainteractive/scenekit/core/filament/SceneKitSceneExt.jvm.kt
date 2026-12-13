package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.flow.StateFlow
import ru.astrainteractive.scenekit.core.model.SceneFrame

public val SceneKitScene.frames: StateFlow<SceneFrame?>
    get() = target.offscreen.frames

public fun SceneKitScene.resize(
    width: Int,
    height: Int,
    frameHeight: Int = 0,
) {
    driver.executor.runOnLane {
        target.offscreen.resize(width, height)
        target.stage.setFrameHeight(frameHeight)
    }
}
