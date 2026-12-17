package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFIndexBuffer
import cnames.structs.SKFVertexBuffer
import kotlinx.cinterop.CPointer
import ru.astrainteractive.scenekit.core.geometry.model.MeshBox

internal class GeometryPart(
    val vertices: CPointer<SKFVertexBuffer>,
    val indices: CPointer<SKFIndexBuffer>,
    val indexCount: Int,
    val box: MeshBox,
    val materialId: String?,
)
