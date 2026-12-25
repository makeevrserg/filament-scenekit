package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloud
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloudPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPop
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheepPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import kotlin.time.Duration

internal fun MeadowState.findSheepSlot(): Int? {
    val reserved = clouds.mapNotNull { cloud -> (cloud.phase as? MeadowCloudPhase.Falling)?.sheepSlot }
    val candidates = sheep.indices.filter { slot -> slot !in reserved && sheep[slot].phase !is MeadowSheepPhase.Held }
    val freeSlot = candidates.firstOrNull { slot -> sheep[slot].isFree() }
    return freeSlot ?: candidates.minByOrNull { slot -> sheep[slot].order }
}

internal fun MeadowState.findCloudSlot(): Int? {
    val freeSlot = clouds.indices.firstOrNull { slot -> clouds[slot].phase is MeadowCloudPhase.Hidden }
    if (freeSlot != null) return freeSlot
    return clouds
        .indices
        .filter { slot -> clouds[slot].phase is MeadowCloudPhase.Floating }
        .minByOrNull { slot -> clouds[slot].order }
}

internal fun MeadowState.spawnCloud(slot: Int, position: MeadowPoint, proportion: Float): MeadowState {
    val cloud = MeadowCloud(
        position = position,
        proportion = proportion,
        grown = Duration.ZERO,
        order = nextOrder,
        phase = MeadowCloudPhase.Held,
        departing = clouds[slot].buildPuff()
    )
    return copy(clouds = clouds.replaceAt(slot, cloud), nextOrder = nextOrder + 1)
}

internal fun MeadowState.spawnPop(position: MeadowPoint, size: Float): MeadowState {
    val slot = pops.indices.maxBy { index -> pops[index].progress }
    val pop = MeadowPop(
        position = position,
        size = size,
        progress = 0f
    )
    return copy(pops = pops.replaceAt(slot, pop))
}
