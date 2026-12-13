package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import com.google.android.filament.Engine
import com.google.android.filament.Fence

internal class RetiringOutput(
    val window: Long,
    val output: SceneOutput.Texture,
    val fence: Fence,
) {
    private var textureToRelease: SurfaceTexture? = null

    fun scheduleTextureRelease(texture: SurfaceTexture) {
        textureToRelease = texture
    }

    fun finish(engine: Engine) {
        Engine.releaseNativeWindow(window)
        output.release()
        textureToRelease?.release()
        engine.destroyFence(fence)
    }
}
