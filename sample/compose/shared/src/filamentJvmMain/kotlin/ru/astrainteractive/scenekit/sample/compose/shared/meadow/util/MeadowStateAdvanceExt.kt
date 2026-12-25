package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloudPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPop
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheep
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowSheepPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTouch
import kotlin.math.exp
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.DurationUnit

private const val SHEEP_POP_SIZE = 1f
private const val LANDING_POP_SIZE = 0.7f
private const val GROUND_CLEARANCE = 0.5f
private const val DEPTH_SPEED = 6f
private const val GRIP_SPEED = 10f

private val POP_SHRINK_DURATION = 120.milliseconds

private fun MeadowState.popHeldSheep(): MeadowState {
    val hold = touch as? MeadowTouch.Hold ?: return this
    val held = sheep[hold.sheepSlot]
    val heldPhase = held.phase as? MeadowSheepPhase.Held ?: return this
    val cloudSlot = findCloudSlot()
    if (cloudSlot == null || !heldPhase.isReadyToPop()) return this
    val center = held.computeBodyCenter()
    val carry = MeadowTouch.Carry(
        frame = hold.frame,
        start = hold.start,
        pointer = hold.pointer,
        cloudSlot = cloudSlot,
        grip = projectPoint(hold.frame, center).center - hold.pointer,
        travel = hold.pointer.minus(hold.start).getDistance()
    )
    val popped = copy(sheep = sheep.replaceAt(hold.sheepSlot, held.vanish(POP_SHRINK_DURATION)), touch = carry)
    val burst = popped.spawnPop(center, SHEEP_POP_SIZE)
    return burst.spawnCloud(
        slot = cloudSlot,
        position = center,
        proportion = held.size / computeSheepSize(held.depth)
    )
}

private fun MeadowState.landCloud(slot: Int): MeadowState {
    val cloud = clouds[slot]
    val falling = cloud.findFinishedFall() ?: return this
    val depth = -falling.to.z
    val grown = MeadowSheep(
        x = falling.to.x,
        depth = depth,
        yaw = falling.sheepYaw,
        size = cloud.computeSheepSizeAt(depth),
        order = nextOrder,
        phase = MeadowSheepPhase.Growing(Duration.ZERO)
    )
    val landed = copy(
        sheep = sheep.replaceAt(falling.sheepSlot, grown),
        clouds = clouds.replaceAt(slot, cloud.copy(phase = MeadowCloudPhase.Vanishing(Duration.ZERO))),
        nextOrder = nextOrder + 1
    )
    return landed.spawnPop(falling.to, LANDING_POP_SIZE)
}

private fun MeadowState.carryCloud(step: Duration): MeadowState {
    val carry = touch as? MeadowTouch.Carry ?: return this
    val cloud = clouds[carry.cloudSlot]
    val seconds = step.toDouble(DurationUnit.SECONDS).toFloat()
    val grip = carry.grip * exp(-GRIP_SPEED * seconds)
    val ray = carry.frame.buildRay(carry.pointer + grip)
    val ground = ray.findGroundPoint()
    val targetDepth = if (ground == null) SKY_DEPTH else -ground.z - GROUND_CLEARANCE
    val depth = targetDepth - (cloud.position.z + targetDepth) * exp(-DEPTH_SPEED * seconds)
    return copy(
        clouds = clouds.replaceAt(carry.cloudSlot, cloud.copy(position = ray.computePointAt(depth))),
        touch = carry.copy(grip = grip)
    )
}

internal fun MeadowState.isAnimating(): Boolean {
    val hasMovingSheep = sheep.any(MeadowSheep::isAnimating)
    val hasCloud = clouds.any { cloud -> cloud.phase !is MeadowCloudPhase.Hidden }
    val hasPop = pops.any(MeadowPop::isAnimating)
    return hasMovingSheep.or(hasCloud).or(hasPop).or(touch != null)
}

internal fun MeadowState.advance(step: Duration): MeadowState {
    val aged = copy(
        sheep = sheep.map { current -> current.copy(phase = current.phase.advance(step)) },
        clouds = clouds.map { cloud -> cloud.advance(step) },
        pops = pops.map { pop -> pop.advance(step) }
    )
    return aged
        .clouds
        .indices
        .fold(aged.popHeldSheep()) { state, slot -> state.landCloud(slot) }
        .carryCloud(step)
}
