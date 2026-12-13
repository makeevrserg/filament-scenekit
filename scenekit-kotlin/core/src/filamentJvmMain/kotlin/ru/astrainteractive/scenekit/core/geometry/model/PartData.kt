package ru.astrainteractive.scenekit.core.geometry.model

internal class PartData(
    private val positionValues: Lazy<FloatArray>,
    private val normalValues: Lazy<FloatArray?>,
    private val uvValues: Lazy<FloatArray?>,
    private val indexValues: Lazy<IntArray>,
) {
    val positions: FloatArray
        get() = positionValues.value

    val normals: FloatArray?
        get() = normalValues.value

    val uvs: FloatArray?
        get() = uvValues.value

    val indices: IntArray
        get() = indexValues.value
}
