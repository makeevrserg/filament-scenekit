package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.core.model.BindingValue
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloud
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPop
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheep
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState

private fun MeadowSheep.buildNumbers(slot: Int): Map<String, Float> {
    return buildMap {
        put("sheep_${slot}_x", x)
        put("sheep_${slot}_y", computeGroundHeight(x, depth))
        put("sheep_${slot}_z", -depth)
        put("sheep_${slot}_yaw", yaw)
        put("sheep_${slot}_size", this@buildNumbers.size * phase.computeScale())
        put("sheep_${slot}_fat", phase.computeFat())
    }
}

private fun MeadowCloud.buildNumbers(slot: Int): Map<String, Float> {
    val shownPosition = departing?.position ?: position
    val shownSize = departing?.computeSize() ?: computeSize()
    return buildMap {
        put("cloud_${slot}_x", shownPosition.x)
        put("cloud_${slot}_y", shownPosition.y)
        put("cloud_${slot}_z", shownPosition.z)
        put("cloud_${slot}_w", CLOUD_HALF_WIDTH * shownSize)
        put("cloud_${slot}_h", CLOUD_HALF_HEIGHT * shownSize)
    }
}

private fun MeadowPop.buildNumbers(slot: Int): Map<String, Float> {
    return buildMap {
        put("pop_${slot}_x", position.x)
        put("pop_${slot}_y", position.y)
        put("pop_${slot}_z", position.z)
        put("pop_${slot}_t", progress)
        put("pop_${slot}_size", this@buildNumbers.size)
    }
}

internal fun MeadowState.buildBindings(shown: MeadowState?): Map<String, BindingValue> {
    val numbers = buildMap<String, Float> {
        if (cameraTilt != shown?.cameraTilt) {
            put("cam_x", cameraTilt.x)
            put("cam_y", cameraTilt.y)
        }
        sheep.forEachIndexed { slot, current ->
            if (current != shown?.sheep?.get(slot)) putAll(current.buildNumbers(slot))
        }
        clouds.forEachIndexed { slot, current ->
            if (current != shown?.clouds?.get(slot)) putAll(current.buildNumbers(slot))
        }
        pops.forEachIndexed { slot, current ->
            if (current != shown?.pops?.get(slot)) putAll(current.buildNumbers(slot))
        }
    }
    return numbers.mapValues { entry -> BindingValue.Number(entry.value.toDouble()) }
}
