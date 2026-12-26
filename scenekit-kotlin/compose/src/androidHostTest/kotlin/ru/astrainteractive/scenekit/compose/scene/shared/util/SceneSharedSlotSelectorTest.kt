@file:Suppress("FunctionNaming")

package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.unit.IntSize
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedSlotEntry
import ru.astrainteractive.scenekit.core.model.SceneViewportCrop
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class SceneSharedSlotSelectorTest {
    private fun createEntry(
        slotId: Any,
        isActive: Boolean,
        activationSeq: Long,
    ): SceneSharedSlotEntry {
        return SceneSharedSlotEntry(
            slotId = slotId,
            token = Any(),
            scene = null,
            isActive = isActive,
            cornerRadiusPx = 0f,
            frameHeightPixels = 0,
            alpha = 1f,
            overlayKey = null,
            allowHandoffRetention = true,
            transitionGroupKey = null,
            activationSeq = activationSeq,
        )
    }

    @Test
    fun GIVEN_multiple_slots_WHEN_selecting_active_slot_THEN_picks_newest_active_slot() {
        val slots = listOf(
            createEntry(slotId = "card-old", isActive = true, activationSeq = 1L),
            createEntry(slotId = "session-new", isActive = true, activationSeq = 2L),
            createEntry(slotId = "card-inactive", isActive = false, activationSeq = 5L),
        )

        val selected = selectActiveSharedSlot(slots)

        assertEquals("session-new", selected?.slotId)
    }

    @Test
    fun GIVEN_only_inactive_slots_WHEN_selecting_active_slot_THEN_returns_null() {
        val slots = listOf(
            createEntry(slotId = "card-1", isActive = false, activationSeq = 1L),
            createEntry(slotId = "card-2", isActive = false, activationSeq = 2L),
        )

        assertNull(selectActiveSharedSlot(slots))
    }

    @Test
    fun GIVEN_animating_transition_WHEN_computing_viewport_crop_THEN_disables_crop_for_fullscreen_render() {
        val crop = computeSharedViewportCrop(
            targetRect = Rect(52f, 420f, 1028f, 1740f),
            hostSize = IntSize(1080, 2400),
            isAnimating = true,
        )

        assertEquals(SceneViewportCrop(width = 0, height = 0), crop)
    }

    @Test
    fun GIVEN_settled_card_slot_WHEN_computing_viewport_crop_THEN_pads_and_quantizes_without_jitter() {
        val hostSize = IntSize(1080, 2400)
        val resting = computeSharedViewportCrop(
            targetRect = Rect(52f, 420f, 1028f, 1740f),
            hostSize = hostSize,
            isAnimating = false,
        )
        val jittered = computeSharedViewportCrop(
            targetRect = Rect(52.4f, 420.3f, 1027.9f, 1739.8f),
            hostSize = hostSize,
            isAnimating = false,
        )
        val swipedOffscreen = computeSharedViewportCrop(
            targetRect = Rect(452f, 420f, 1428f, 1740f),
            hostSize = hostSize,
            isAnimating = false,
        )

        assertEquals(SceneViewportCrop(width = 992, height = 1344), resting)
        assertEquals(resting, jittered)
        assertEquals(resting, swipedOffscreen)
    }

    @Test
    fun GIVEN_fullscreen_slot_WHEN_computing_viewport_crop_THEN_returns_zero_crop() {
        val crop = computeSharedViewportCrop(
            targetRect = Rect(0f, 0f, 1080f, 2400f),
            hostSize = IntSize(1080, 2400),
            isAnimating = false,
        )

        assertEquals(SceneViewportCrop(width = 0, height = 0), crop)
    }

    @Test
    fun GIVEN_two_rects_WHEN_interpolating_THEN_returns_endpoints_and_midpoint() {
        val from = Rect(100f, 200f, 500f, 800f)
        val to = Rect(0f, 0f, 1000f, 2000f)

        assertEquals(from, interpolateRect(from, to, 0f))
        assertEquals(Rect(50f, 100f, 750f, 1400f), interpolateRect(from, to, 0.5f))
        assertEquals(to, interpolateRect(from, to, 1f))
    }
}
