package ru.astrainteractive.scenekit.core.util

import sceneapi.v1.Rgb

internal fun Rgb.toOpaqueRgba(): FloatArray {
    return floatArrayOf(
        r,
        g,
        b,
        1f,
    )
}
