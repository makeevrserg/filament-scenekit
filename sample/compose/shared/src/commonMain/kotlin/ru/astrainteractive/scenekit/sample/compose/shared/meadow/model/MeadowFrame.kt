package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import androidx.compose.ui.geometry.Offset
import kotlin.time.Duration

internal data class MeadowFrame(
    val width: Float,
    val height: Float,
    val frameHeight: Float,
    val density: Float,
    val camera: Offset,
    val playedTime: Duration
)
