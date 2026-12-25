package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import kotlin.math.absoluteValue

private const val SMALLEST_CHANGE = 0.002f

internal fun MeadowState.tiltCamera(offset: Offset): MeadowState {
    val change = offset - cameraTilt
    val isNoticeable = change.x.absoluteValue >= SMALLEST_CHANGE || change.y.absoluteValue >= SMALLEST_CHANGE
    return if (isNoticeable || offset == Offset.Zero) copy(cameraTilt = offset) else this
}
