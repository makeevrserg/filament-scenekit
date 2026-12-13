package ru.astrainteractive.scenekit.core.filament

import android.graphics.SurfaceTexture
import android.view.Surface

internal sealed interface SceneOutput {
    fun acquireSurface(): Surface

    fun isSameTarget(other: SceneOutput): Boolean

    fun release()

    class Texture(val texture: SurfaceTexture) : SceneOutput {
        private var ownedSurface: Surface? = null

        override fun acquireSurface(): Surface {
            return ownedSurface ?: Surface(texture).also { created -> ownedSurface = created }
        }

        override fun isSameTarget(other: SceneOutput): Boolean = other is Texture && other.texture === texture

        override fun release() {
            ownedSurface?.release()
            ownedSurface = null
        }
    }

    class Holder(private val surface: Surface) : SceneOutput {
        override fun acquireSurface(): Surface = surface

        override fun isSameTarget(other: SceneOutput): Boolean = other is Holder && other.surface === surface

        override fun release() = Unit
    }
}
