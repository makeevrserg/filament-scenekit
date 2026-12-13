package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Box
import com.google.android.filament.IndexBuffer
import com.google.android.filament.VertexBuffer
import ru.astrainteractive.scenekit.core.geometry.model.PartData

internal class GeometryPart(
    val vertices: VertexBuffer,
    val indices: IndexBuffer,
    val box: Box,
    val materialId: String?,
    val data: PartData,
)
