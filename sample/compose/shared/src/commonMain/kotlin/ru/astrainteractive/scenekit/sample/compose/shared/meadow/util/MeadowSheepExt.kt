package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheep
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheepPhase
import kotlin.time.Duration

internal const val SHEEP_BODY_HEIGHT = 0.31f

internal fun MeadowSheep.isFree(): Boolean {
    return phase is MeadowSheepPhase.Hidden || phase is MeadowSheepPhase.Vanishing
}

internal fun MeadowSheep.isTouchable(): Boolean {
    return phase is MeadowSheepPhase.Standing || phase is MeadowSheepPhase.Settling
}

internal fun MeadowSheep.isAnimating(): Boolean {
    return phase !is MeadowSheepPhase.Hidden && phase !is MeadowSheepPhase.Standing
}

internal fun MeadowSheep.computeBodyCenter(): MeadowPoint {
    return MeadowPoint(
        x = x,
        y = computeGroundHeight(x, depth) + SHEEP_BODY_HEIGHT * size,
        z = -depth
    )
}

internal fun MeadowSheep.hold(): MeadowSheep {
    return copy(phase = MeadowSheepPhase.Held(elapsed = Duration.ZERO, startFat = phase.computeFat()))
}

internal fun MeadowSheep.settle(): MeadowSheep {
    return copy(phase = MeadowSheepPhase.Settling(elapsed = Duration.ZERO, startFat = phase.computeFat()))
}

internal fun MeadowSheep.vanish(duration: Duration): MeadowSheep {
    return copy(
        phase = MeadowSheepPhase.Vanishing(
            elapsed = Duration.ZERO,
            duration = duration,
            startFat = phase.computeFat(),
            startScale = phase.computeScale()
        )
    )
}
