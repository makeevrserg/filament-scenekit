package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTouch

private const val DROP_TRAVEL_DP = 40f
private const val THROW_SECONDS = 0.12f

internal fun MeadowTouch.Carry.findLanding(velocity: Offset): MeadowPoint? {
    if (travel <= DROP_TRAVEL_DP * frame.density) return null
    return frame
        .buildRay(pointer)
        .findGroundPoint()
        ?: frame.buildRay(pointer + velocity * THROW_SECONDS).findGroundPoint()
}
