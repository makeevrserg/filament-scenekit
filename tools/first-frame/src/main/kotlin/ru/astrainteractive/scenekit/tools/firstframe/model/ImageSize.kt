package ru.astrainteractive.scenekit.tools.firstframe.model

internal data class ImageSize(
    val width: Int,
    val height: Int
) {
    init {
        require(width in 1..MAX_SIDE) { "Width $width is outside 1..$MAX_SIDE" }
        require(height in 1..MAX_SIDE) { "Height $height is outside 1..$MAX_SIDE" }
    }

    companion object {
        const val MAX_SIDE = 16_384
        val DEFAULT = ImageSize(width = 1206, height = 2622)
    }
}
