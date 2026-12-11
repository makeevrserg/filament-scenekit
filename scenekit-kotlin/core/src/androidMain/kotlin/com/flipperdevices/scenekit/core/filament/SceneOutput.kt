package com.flipperdevices.scenekit.core.filament

import android.graphics.SurfaceTexture
import android.view.Surface

internal sealed interface SceneOutput {
    val surface: Surface

    fun release()

    class Texture(val texture: SurfaceTexture) : SceneOutput {
        override val surface: Surface = Surface(texture)

        override fun release() {
            surface.release()
        }
    }

    class Holder(override val surface: Surface) : SceneOutput {
        override fun release() = Unit
    }
}
