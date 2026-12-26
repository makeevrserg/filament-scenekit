package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Texture

internal class ModuleChunk(
    val entity: Int,
    rows: Int,
    val capacityRows: Int,
    val texture: Texture,
    val drawables: List<Drawable>,
    val pass: MotionPass?,
) {
    var rows: Int = rows
        private set
    var isInScene: Boolean = false
        private set
    var hasUploadedFullBasis: Boolean = false
        private set
    var basisCache: BasisCache = BasisCache.Uncaptured
        private set

    fun updateRows(value: Int) {
        if (rows == value) return
        rows = value
        hasUploadedFullBasis = false
        basisCache = BasisCache.Uncaptured
    }

    fun updateInScene(shown: Boolean) {
        isInScene = shown
    }

    fun markFullBasisUploaded() {
        hasUploadedFullBasis = true
    }

    fun invalidateFullBasis() {
        hasUploadedFullBasis = false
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
