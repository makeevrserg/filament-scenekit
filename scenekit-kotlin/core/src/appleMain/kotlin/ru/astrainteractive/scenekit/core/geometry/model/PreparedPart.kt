package ru.astrainteractive.scenekit.core.geometry.model

internal class PreparedPart(
    val count: Int,
    val positions: ByteArray,
    val quats: ShortArray,
    val colors: ByteArray,
    val uvs: ByteArray,
    val indices: IntArray,
    val box: MeshBox,
    val materialId: String?,
)
