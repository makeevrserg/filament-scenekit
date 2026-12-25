package ru.astrainteractive.scenekit.sample.compose.shared.meadow.model

import androidx.compose.ui.geometry.Offset

internal sealed interface MeadowTouch {
    val frame: MeadowFrame
    val start: Offset
    val pointer: Offset

    data class Pending(
        override val frame: MeadowFrame,
        override val start: Offset,
        override val pointer: Offset
    ) : MeadowTouch

    data class Hold(
        override val frame: MeadowFrame,
        override val start: Offset,
        override val pointer: Offset,
        val sheepSlot: Int
    ) : MeadowTouch

    data class Carry(
        override val frame: MeadowFrame,
        override val start: Offset,
        override val pointer: Offset,
        val cloudSlot: Int,
        val grip: Offset,
        val travel: Float
    ) : MeadowTouch
}
