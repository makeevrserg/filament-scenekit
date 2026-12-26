package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import com.google.android.filament.Engine
import com.google.android.filament.Fence
import com.google.android.filament.NativeWindowReference

internal class RetiringOutput(
    val window: NativeWindowReference?,
    val output: SceneOutput.Texture,
    val fence: Fence,
) {
    private var textureToRelease: SurfaceTexture? = null

    fun scheduleTextureRelease(texture: SurfaceTexture) {
        textureToRelease = texture
    }

    fun finish(engine: Engine) {
        window?.close()
        output.release()
        textureToRelease?.release()
        engine.destroyFence(fence)
    }
}
