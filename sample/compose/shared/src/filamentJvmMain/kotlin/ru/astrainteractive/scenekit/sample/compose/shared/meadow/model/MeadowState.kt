package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import androidx.compose.ui.geometry.Offset

internal data class MeadowState(
    val sheep: List<MeadowSheep>,
    val clouds: List<MeadowCloud>,
    val pops: List<MeadowPop>,
    val touch: MeadowTouch?,
    val cameraTilt: Offset,
    val nextOrder: Int
)
