package ru.astrainteractive.scenekit.core.filament

import ru.astrainteractive.scenekit.core.geometry.model.PartData

internal class PreparedPart(
    val buffers: GpuBuffers,
    val materialId: String?,
    val data: PartData,
)
