package ru.astrainteractive.scenekit.core.geometry.model

internal class MeshStreams(
    val positions: FloatArray,
    val normals: FloatArray,
    val uvs: FloatArray,
    val colors: FloatArray,
    val tangents: FloatArray,
    val indices: IntArray,
) {
    val vertexCount: Int get() = positions.size / VertexLayout.POSITION_COMPONENTS
}
