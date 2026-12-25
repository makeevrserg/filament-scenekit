package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloud
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloudPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPop
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheep
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheepPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import kotlin.time.Duration

private const val SHEEP_SLOTS = 12
private const val CLOUD_SLOTS = 5
private const val POP_SLOTS = 2

private val INITIAL_SHEEP = listOf(
    buildStandingSheep(
        x = -5.53f,
        z = -42.05f,
        yaw = -1.45f,
        size = 1.31f
    ),
    buildStandingSheep(
        x = 1.30f,
        z = -49.4f,
        yaw = -0.1f,
        size = 1.31f
    ),
    buildStandingSheep(
        x = 4.10f,
        z = -49.45f,
        yaw = -1.2f,
        size = 1.40f
    ),
    buildStandingSheep(
        x = 2.88f,
        z = -41.15f,
        yaw = -0.8f,
        size = 1.28f
    ),
    buildStandingSheep(
        x = 6.81f,
        z = -39.85f,
        yaw = -0.5f,
        size = 1.28f
    ),
    buildStandingSheep(
        x = -2.79f,
        z = -25.2f,
        yaw = -1.40f,
        size = 1.05f
    ),
    buildStandingSheep(
        x = -4.21f,
        z = -23.05f,
        yaw = -0.9f,
        size = 0.91f
    ),
    buildStandingSheep(
        x = -0.88f,
        z = -15.85f,
        yaw = 1.05f,
        size = 0.87f
    )
)

private val HIDDEN_POSITION = MeadowPoint(
    x = 0f,
    y = 6f,
    z = -20f
)

private val HIDDEN_SHEEP = MeadowSheep(
    x = 0f,
    depth = 30f,
    yaw = 0f,
    size = 0f,
    order = 0,
    phase = MeadowSheepPhase.Hidden
)

private val HIDDEN_CLOUD = MeadowCloud(
    position = HIDDEN_POSITION,
    proportion = 1f,
    grown = Duration.ZERO,
    order = 0,
    phase = MeadowCloudPhase.Hidden,
    departing = null
)

private val FINISHED_POP = MeadowPop(
    position = HIDDEN_POSITION,
    size = 1f,
    progress = 1f
)

private fun buildStandingSheep(
    x: Float,
    z: Float,
    yaw: Float,
    size: Float
): MeadowSheep {
    return MeadowSheep(
        x = x,
        depth = -z,
        yaw = yaw,
        size = size,
        order = 0,
        phase = MeadowSheepPhase.Standing
    )
}

internal fun buildInitialMeadow(): MeadowState {
    return MeadowState(
        sheep = List(SHEEP_SLOTS) { slot -> INITIAL_SHEEP.getOrElse(slot) { HIDDEN_SHEEP }.copy(order = slot) },
        clouds = List(CLOUD_SLOTS) { HIDDEN_CLOUD },
        pops = List(POP_SLOTS) { FINISHED_POP },
        touch = null,
        cameraTilt = Offset.Zero,
        nextOrder = SHEEP_SLOTS
    )
}
