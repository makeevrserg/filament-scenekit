package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import androidx.compose.ui.geometry.Offset
import kotlin.time.Duration

internal data class MeadowTilt(
    val neutral: MeadowPoint,
    val lean: Offset,
    val timestamp: Duration
)
