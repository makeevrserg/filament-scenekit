package ru.astrainteractive.scenekit.tools.firstframe.util

import ru.astrainteractive.scenekit.core.model.SceneCapture

private const val BYTES_PER_PIXEL = 4
private const val BYTE_MASK = 0xFF

internal fun SceneCapture.toPackedRgb(): IntArray {
    return IntArray(width * height) { index ->
        val offset = index * BYTES_PER_PIXEL
        val red = rgba[offset].toInt() and BYTE_MASK
        val green = rgba[offset + 1].toInt() and BYTE_MASK
        val blue = rgba[offset + 2].toInt() and BYTE_MASK
        (red shl 16) or (green shl 8) or blue
    }
}
