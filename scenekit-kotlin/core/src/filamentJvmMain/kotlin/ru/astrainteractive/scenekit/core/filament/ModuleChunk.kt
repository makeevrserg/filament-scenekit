package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Texture

internal class ModuleChunk(
    val entity: Int,
    val rows: Int,
    val texture: Texture,
    val drawables: List<Drawable>,
) {
    var isInScene: Boolean = false
        private set
    var basisCache: BasisCache = BasisCache.Uncaptured
        private set

    fun updateInScene(shown: Boolean) {
        isInScene = shown
    }

    fun captureBasis(values: LongArray) {
        basisCache = BasisCache.Captured(values)
    }

    fun invalidateBasis(retryFrames: Int) {
        basisCache = BasisCache.Cooldown(retryFrames)
    }

    fun stepBasisCooldown() {
        val current = basisCache as? BasisCache.Cooldown ?: return
        basisCache = if (current.remainingFrames > 1) {
            BasisCache.Cooldown(current.remainingFrames - 1)
        } else {
            BasisCache.Uncaptured
        }
    }

    sealed interface BasisCache {
        data object Uncaptured : BasisCache

        class Captured(val values: LongArray) : BasisCache

        data class Cooldown(val remainingFrames: Int) : BasisCache
    }
}
