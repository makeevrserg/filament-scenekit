package ru.astrainteractive.scenekit.sample.compose.shared.meadow.util

import androidx.compose.ui.geometry.Offset
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowCloudPhase
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowFrame
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowPoint
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTouch
import kotlin.math.absoluteValue
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds

internal const val SKY_DEPTH = 26f

private val REUSE_SHRINK_DURATION = 300.milliseconds

private fun MeadowState.grabCloud(
    slot: Int,
    frame: MeadowFrame,
    start: Offset,
    pointer: Offset
): MeadowState {
    val cloud = clouds[slot]
    return copy(
        clouds = clouds.replaceAt(slot, cloud.copy(phase = MeadowCloudPhase.Held)),
        touch = MeadowTouch.Carry(
            frame = frame,
            start = start,
            pointer = pointer,
            cloudSlot = slot,
            grip = projectPoint(frame, cloud.position).center - pointer,
            travel = pointer.minus(start).getDistance()
        )
    )
}

private fun MeadowState.moveBigCloud(
    pending: MeadowTouch.Pending,
    pointer: Offset,
    touchSlop: Float
): MeadowState {
    val offset = pointer - pending.start
    if (offset.getDistance() < touchSlop) return copy(touch = pending.copy(pointer = pointer))
    val slot = findCloudSlot()
    val isVertical = offset.y.absoluteValue > offset.x.absoluteValue
    if (slot == null || !isVertical) return copy(touch = null)
    val spawned = spawnCloud(
        slot = slot,
        position = pending.frame.buildRay(pointer).computePointAt(SKY_DEPTH),
        proportion = 1f
    )
    return spawned.grabCloud(
        slot = slot,
        frame = pending.frame,
        start = pending.start,
        pointer = pointer
    )
}

private fun MeadowState.moveHeldSheep(
    hold: MeadowTouch.Hold,
    pointer: Offset,
    touchSlop: Float
): MeadowState {
    if (pointer.minus(hold.start).getDistance() < touchSlop) return copy(touch = hold.copy(pointer = pointer))
    return copy(sheep = sheep.replaceAt(hold.sheepSlot, sheep[hold.sheepSlot].settle()), touch = null)
}

private fun MeadowState.dropCloud(
    slot: Int,
    landing: MeadowPoint,
    sheepSlot: Int,
    sheepYaw: Float
): MeadowState {
    val cloud = clouds[slot]
    val reused = sheep[sheepSlot]
    val bodyHeight = SHEEP_BODY_HEIGHT * cloud.computeSheepSizeAt(-landing.z)
    val falling = MeadowCloudPhase.Falling(
        elapsed = Duration.ZERO,
        from = cloud.position,
        to = landing.copy(y = landing.y + bodyHeight),
        sheepSlot = sheepSlot,
        sheepYaw = sheepYaw
    )
    return copy(
        sheep = sheep.replaceAt(sheepSlot, if (reused.isFree()) reused else reused.vanish(REUSE_SHRINK_DURATION)),
        clouds = clouds.replaceAt(slot, cloud.copy(phase = falling))
    )
}

private fun MeadowState.releaseCloud(
    carry: MeadowTouch.Carry,
    velocity: Offset?,
    sheepYaw: Float
): MeadowState {
    val slot = carry.cloudSlot
    val landing = velocity?.let(carry::findLanding)
    val sheepSlot = findSheepSlot()
    if (landing == null || sheepSlot == null) return copy(clouds = clouds.replaceAt(slot, clouds[slot].release()))
    return dropCloud(
        slot = slot,
        landing = landing,
        sheepSlot = sheepSlot,
        sheepYaw = sheepYaw
    )
}

internal fun MeadowState.press(frame: MeadowFrame, pointer: Offset): MeadowState {
    val touchedCloud = findTouchedCloud(
        state = this,
        frame = frame,
        pointer = pointer
    )
    if (touchedCloud != null) {
        return grabCloud(
            slot = touchedCloud,
            frame = frame,
            start = pointer,
            pointer = pointer
        )
    }
    val touchedSheep = findTouchedSheep(
        state = this,
        frame = frame,
        pointer = pointer
    )
    if (touchedSheep != null) {
        val hold = MeadowTouch.Hold(
            frame = frame,
            start = pointer,
            pointer = pointer,
            sheepSlot = touchedSheep
        )
        return copy(sheep = sheep.replaceAt(touchedSheep, sheep[touchedSheep].hold()), touch = hold)
    }
    val pending = MeadowTouch.Pending(
        frame = frame,
        start = pointer,
        pointer = pointer
    )
    return copy(touch = pending.takeIf { frame.isBigCloudAt(pointer) })
}

internal fun MeadowState.move(pointer: Offset, touchSlop: Float): MeadowState {
    return when (touch) {
        null -> this
        is MeadowTouch.Pending -> {
            moveBigCloud(
                pending = touch,
                pointer = pointer,
                touchSlop = touchSlop
            )
        }

        is MeadowTouch.Hold -> {
            moveHeldSheep(
                hold = touch,
                pointer = pointer,
                touchSlop = touchSlop
            )
        }

        is MeadowTouch.Carry -> {
            val travel = pointer.minus(touch.start).getDistance().coerceAtLeast(touch.travel)
            copy(touch = touch.copy(pointer = pointer, travel = travel))
        }
    }
}

internal fun MeadowState.release(velocity: Offset?, sheepYaw: Float): MeadowState {
    val released = when (touch) {
        null, is MeadowTouch.Pending -> this
        is MeadowTouch.Hold -> copy(sheep = sheep.replaceAt(touch.sheepSlot, sheep[touch.sheepSlot].settle()))
        is MeadowTouch.Carry -> {
            releaseCloud(
                carry = touch,
                velocity = velocity,
                sheepYaw = sheepYaw
            )
        }
    }
    return released.copy(touch = null)
}
