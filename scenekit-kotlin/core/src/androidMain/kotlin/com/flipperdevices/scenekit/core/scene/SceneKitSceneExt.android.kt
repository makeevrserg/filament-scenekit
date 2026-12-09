package com.flipperdevices.scenekit.core.scene

import android.view.TextureView

public fun SceneKitScene.attach(view: TextureView) {
    target.attach(view)
}

public fun SceneKitScene.detach(view: TextureView) {
    target.detach(view)
}
