package com.flipperdevices.scenekit.core.scene

import com.flipperdevices.scenekit.core.model.SceneFrame
import kotlinx.coroutines.flow.StateFlow

public val SceneKitScene.frames: StateFlow<SceneFrame?> get() = target.offscreen.frames

public fun SceneKitScene.resize(width: Int, height: Int) {
    runOnLane {
        target.offscreen.resize(width, height)
        if (height > 0) target.renderer.setAspect(width.toDouble() / height)
    }
}
