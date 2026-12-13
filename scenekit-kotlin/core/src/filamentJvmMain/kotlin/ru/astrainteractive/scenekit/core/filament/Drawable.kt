package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.MaterialInstance

internal class Drawable(
    val part: GeometryPart,
    val materialId: String,
    val instance: MaterialInstance,
)
