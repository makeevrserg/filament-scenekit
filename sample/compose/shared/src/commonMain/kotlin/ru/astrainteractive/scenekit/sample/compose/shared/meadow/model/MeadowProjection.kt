package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import androidx.compose.ui.geometry.Offset

internal data class MeadowProjection(
    val center: Offset,
    val pixelsPerMeter: Float
)
