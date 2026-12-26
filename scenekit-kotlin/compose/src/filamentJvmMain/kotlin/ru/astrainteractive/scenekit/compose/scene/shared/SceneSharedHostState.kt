package ru.astrainteractive.scenekit.compose.scene.shared

import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.unit.IntSize
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedSlotEntry
import ru.astrainteractive.scenekit.compose.scene.shared.util.selectActiveSharedSlot
import ru.astrainteractive.scenekit.core.filament.SceneKitScene

public class SceneSharedHostState {
    private val slots = mutableStateMapOf<Any, SceneSharedSlotEntry>()
    private val slotBounds = mutableStateMapOf<Any, Rect>()
    private val slotCoordinates = HashMap<Any, SlotCoordinatesRecord>()
    private var hostCoordinates: LayoutCoordinates? = null
    private var nextActivationSeq = 0L

    internal var hostSize: IntSize by mutableStateOf(IntSize.Zero)
        private set

    internal val activeSlot: SceneSharedSlotEntry? by derivedStateOf {
        selectActiveSharedSlot(slots.values)
    }

    public val activeScene: SceneKitScene?
        get() = activeSlot?.scene

    public val activeSlotId: Any?
        get() = activeSlot?.slotId

    public val activeOverlayKey: Any?
        get() = activeSlot?.overlayKey

    public var activeReadyScene: SceneKitScene? by mutableStateOf(null)
        internal set

    public var activeReadySlotId: Any? by mutableStateOf(null)
        internal set

    private fun refreshBoundsForSlot(
        slotId: Any,
        hostCoords: LayoutCoordinates,
        childCoords: LayoutCoordinates,
    ) {
        if (!hostCoords.isAttached || !childCoords.isAttached) return
        val rect = hostCoords.localBoundingBoxOf(childCoords, clipBounds = false)
        if (slotBounds[slotId] != rect) slotBounds[slotId] = rect
    }

    internal fun readBounds(slotId: Any): Rect? = slotBounds[slotId]

    internal fun isSlotRetentionBlocked(slotId: Any): Boolean = slots[slotId]?.allowHandoffRetention == false

    internal fun updateHostCoordinates(coordinates: LayoutCoordinates) {
        hostCoordinates = coordinates
        if (hostSize != coordinates.size) hostSize = coordinates.size
        if (!coordinates.isAttached) return
        slotCoordinates.entries.forEach { (slotId, record) ->
            refreshBoundsForSlot(
                slotId = slotId,
                hostCoords = coordinates,
                childCoords = record.coordinates,
            )
        }
    }

    internal fun upsertSlot(
        slotId: Any,
        token: Any,
        scene: SceneKitScene?,
        isActive: Boolean,
        cornerRadiusPx: Float,
        frameHeightPixels: Int,
        alpha: Float,
        overlayKey: Any?,
        allowHandoffRetention: Boolean,
        transitionGroupKey: Any? = null,
    ) {
        val previous = slots[slotId]
        val activationSeq = when {
            !isActive -> previous?.activationSeq ?: 0L
            previous == null || !previous.isActive -> ++nextActivationSeq
            else -> previous.activationSeq
        }
        val next = SceneSharedSlotEntry(
            slotId = slotId,
            token = token,
            scene = scene,
            isActive = isActive,
            cornerRadiusPx = cornerRadiusPx,
            frameHeightPixels = frameHeightPixels,
            alpha = alpha,
            overlayKey = overlayKey,
            allowHandoffRetention = allowHandoffRetention,
            transitionGroupKey = transitionGroupKey,
            activationSeq = activationSeq,
        )
        if (previous != next) slots[slotId] = next
    }

    internal fun updateSlotCoordinates(
        slotId: Any,
        token: Any,
        coordinates: LayoutCoordinates,
    ) {
        val current = slots[slotId]
        if (current != null && current.token != token) return
        slotCoordinates[slotId] = SlotCoordinatesRecord(
            token = token,
            coordinates = coordinates,
        )
        val hostCoords = hostCoordinates ?: return
        refreshBoundsForSlot(
            slotId = slotId,
            hostCoords = hostCoords,
            childCoords = coordinates,
        )
    }

    internal fun unregisterSlot(slotId: Any, token: Any) {
        val current = slots[slotId]
        if (current != null && current.token != token) return
        slots.remove(slotId)
        slotBounds.remove(slotId)
        if (slotCoordinates[slotId]?.token == token) slotCoordinates.remove(slotId)
    }

    private class SlotCoordinatesRecord(
        val token: Any,
        val coordinates: LayoutCoordinates,
    )
}
