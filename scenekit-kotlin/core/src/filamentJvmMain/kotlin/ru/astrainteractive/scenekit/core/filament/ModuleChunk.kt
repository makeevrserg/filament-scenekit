package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Texture

internal class ModuleChunk(
    val entity: Int,
    val rows: Int,
    val texture: Texture,
    val drawables: List<Drawable>,
) {
    var isInScene: Boolean = false
    var basis: LongArray? = null
    var basisRetryIn: Int = 0
}
