package ru.astrainteractive.scenekit.core.geometry.model

import ru.astrainteractive.scenekit.core.util.toDirectFloatBuffer
import ru.astrainteractive.scenekit.core.util.toDirectIntBuffer
import java.nio.FloatBuffer
import java.nio.IntBuffer

internal class PartData(
    private val positionValues: Lazy<FloatArray>,
    private val normalValues: Lazy<FloatArray?>,
    private val uvValues: Lazy<FloatArray?>,
    private val indexValues: Lazy<IntArray>,
) {
    private val uvBufferValue: Lazy<FloatBuffer?> = lazy { uvValues.value?.toDirectFloatBuffer() }
    private val indexBufferValue: Lazy<IntBuffer> = lazy { indexValues.value.toDirectIntBuffer() }

    val positions: FloatArray
        get() = positionValues.value

    val normals: FloatArray?
        get() = normalValues.value

    val uvs: FloatArray?
        get() = uvValues.value

    val indices: IntArray
        get() = indexValues.value

    val uvBuffer: FloatBuffer?
        get() = uvBufferValue.value

    val indexBuffer: IntBuffer
        get() = indexBufferValue.value
}
