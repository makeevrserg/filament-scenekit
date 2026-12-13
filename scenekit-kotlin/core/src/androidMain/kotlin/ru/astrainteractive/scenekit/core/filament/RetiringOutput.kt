package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import com.google.android.filament.Engine
import com.google.android.filament.Fence

internal class RetiringOutput(
    val window: Long,
    val output: SceneOutput.Texture,
    val fence: Fence,
) {
    var texture: SurfaceTexture? = null

    fun finish(engine: Engine) {
        Engine.releaseNativeWindow(window)
        output.release()
        texture?.release()
        engine.destroyFence(fence)
    }
}
