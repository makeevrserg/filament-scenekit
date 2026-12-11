package com.flipperdevices.scenekit.core.scene

import com.flipperdevices.scenekit.core.model.SceneFrame
import kotlinx.coroutines.flow.StateFlow

public val SceneKitScene.frames: StateFlow<SceneFrame?> get() = target.offscreen.frames

public fun SceneKitScene.resize(width: Int, height: Int, frameHeight: Int = 0) {
    runOnLane {
        target.offscreen.resize(width, height)
        target.stage.setFrameHeight(frameHeight)
    }
}
