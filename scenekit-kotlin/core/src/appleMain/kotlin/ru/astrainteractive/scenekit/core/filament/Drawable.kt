package ru.astrainteractive.scenekit.core.filament

import cnames.structs.SKFMaterialInstance
import kotlinx.cinterop.CPointer

internal class Drawable(
    val part: GeometryPart,
    val materialId: String,
    val instance: CPointer<SKFMaterialInstance>,
)
