package ru.astrainteractive.scenekit.core.util

import java.nio.FloatBuffer

internal fun FloatBuffer.sliceRegion(offset: Int, length: Int): FloatBuffer {
    val view = duplicate()
    view.limit(offset + length)
    view.position(offset)
    return view.slice()
}

internal fun FloatBuffer.toFloatArray(): FloatArray {
    val values = FloatArray(remaining())
    duplicate().get(values)
    return values
}
