@file:Suppress("FunctionNaming")

package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.unit.IntSize
import ru.astrainteractive.scenekit.compose.scene.shared.SceneSharedHostState
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedRenderFrame
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedSlotEntry
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedTransitionPlan
import ru.astrainteractive.scenekit.core.model.SceneViewportCrop
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertIs
import kotlin.test.assertNull
import kotlin.test.assertSame
import kotlin.test.assertTrue

class SceneSharedTransitionTest {
    private class FakeScene(var isClosed: Boolean = false)

    private class FakeSlot(
        val slotId: String,
        val scene: FakeScene?,
        val allowHandoffRetention: Boolean = true,
    )

    private fun isFakeSlotRetainable(slot: FakeSlot): Boolean {
        return slot.allowHandoffRetention && slot.scene?.isClosed == false
    }

    @Test
    fun GIVEN_handoff_gap_between_slots_with_same_scene_WHEN_card_mounts_THEN_retains_scene_and_animates() {
        val scene = FakeScene()
        val sessionSlot = FakeSlot("session", scene)
        val cardSlot = FakeSlot("card", scene)
        val handoff = SceneSharedHandoffState<FakeSlot>()
        val tracker = SceneSharedTransitionTracker()
        val sessionFrame = SceneSharedRenderFrame(
            rect = Rect(0f, 0f, 1080f, 2400f),
            cornerRadiusPx = 0f,
            alpha = 1f,
        )

        val initial = handoff.resolveEffective(sessionSlot, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        assertEquals(sessionSlot, initial)
        assertIs<SceneSharedTransitionPlan.Snap>(tracker.buildPlan(initial?.slotId, initial?.scene))
        handoff.commit(sessionSlot, ::isFakeSlotRetainable)
        tracker.commitSlot(initial?.slotId, initial?.scene)
        tracker.lastDrawnFrame = sessionFrame

        val duringGap = handoff.resolveEffective(null, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        assertEquals(sessionSlot, duringGap)
        assertIs<SceneSharedTransitionPlan.Snap>(tracker.buildPlan(duringGap?.slotId, duringGap?.scene))
        handoff.commit(null, ::isFakeSlotRetainable)
        tracker.commitSlot(duringGap?.slotId, duringGap?.scene)
        assertEquals(sessionFrame, tracker.lastDrawnFrame)

        val afterCardMounted = handoff.resolveEffective(
            active = cardSlot,
            allowRetention = true,
            isRetainable = ::isFakeSlotRetainable,
        )
        assertEquals(cardSlot, afterCardMounted)
        val plan = assertIs<SceneSharedTransitionPlan.Animate>(
            tracker.buildPlan(afterCardMounted?.slotId, afterCardMounted?.scene),
        )
        assertEquals("card", plan.toSlotId)
        assertEquals(sessionFrame, plan.from)
    }

    @Test
    fun GIVEN_slot_disallowing_handoff_retention_WHEN_active_becomes_null_THEN_does_not_retain_slot() {
        val scene = FakeScene()
        val cardSlot = FakeSlot("card-swiped", scene, allowHandoffRetention = false)
        val handoff = SceneSharedHandoffState<FakeSlot>()

        handoff.commit(cardSlot, ::isFakeSlotRetainable)

        assertNull(handoff.resolveEffective(null, allowRetention = true, isRetainable = ::isFakeSlotRetainable))
    }

    @Test
    fun GIVEN_committed_retainable_slot_WHEN_registered_blocked_vs_unregistered_THEN_blocks_only_while_registered() {
        val hostState = SceneSharedHostState()
        val token = Any()
        val scene = FakeScene()
        val cardSlot = FakeSlot("card-1", scene, allowHandoffRetention = true)
        val handoff = SceneSharedHandoffState<FakeSlot>()
        val isRetainable: (FakeSlot) -> Boolean = { slot ->
            slot.allowHandoffRetention &&
                !hostState.isSlotRetentionBlocked(slot.slotId) &&
                slot.scene?.isClosed == false
        }

        hostState.upsertSlot(
            slotId = cardSlot.slotId,
            token = token,
            scene = null,
            isActive = true,
            cornerRadiusPx = 0f,
            frameHeightPixels = 0,
            alpha = 1f,
            overlayKey = null,
            allowHandoffRetention = true,
        )
        handoff.commit(cardSlot, isRetainable)

        hostState.upsertSlot(
            slotId = cardSlot.slotId,
            token = token,
            scene = null,
            isActive = false,
            cornerRadiusPx = 0f,
            frameHeightPixels = 0,
            alpha = 1f,
            overlayKey = null,
            allowHandoffRetention = false,
        )
        assertTrue(hostState.isSlotRetentionBlocked(cardSlot.slotId))
        assertNull(handoff.resolveEffective(null, allowRetention = true, isRetainable = isRetainable))

        hostState.unregisterSlot(cardSlot.slotId, token)
        assertFalse(hostState.isSlotRetentionBlocked(cardSlot.slotId))
        assertSame(cardSlot, handoff.resolveEffective(null, allowRetention = true, isRetainable = isRetainable))
    }

    @Test
    fun GIVEN_retained_slot_WHEN_retention_expires_THEN_clears_effective_slot_and_last_drawn_frame() {
        val scene = FakeScene()
        val sessionSlot = FakeSlot("session", scene)
        val cardSlot = FakeSlot("card", scene)
        val handoff = SceneSharedHandoffState<FakeSlot>()
        val tracker = SceneSharedTransitionTracker()

        handoff.commit(sessionSlot, ::isFakeSlotRetainable)
        tracker.commitSlot(sessionSlot.slotId, sessionSlot.scene)
        tracker.lastDrawnFrame = SceneSharedRenderFrame(
            rect = Rect(0f, 0f, 1080f, 2400f),
            cornerRadiusPx = 0f,
            alpha = 1f,
        )

        handoff.expire()
        val expired = handoff.resolveEffective(null, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        assertNull(expired)
        tracker.commitSlot(null, null)
        assertNull(tracker.lastDrawnFrame)

        val later = handoff.resolveEffective(cardSlot, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        assertEquals(cardSlot, later)
        assertIs<SceneSharedTransitionPlan.Snap>(tracker.buildPlan(later?.slotId, later?.scene))
    }

    @Test
    fun GIVEN_retained_slot_WHEN_scene_closes_THEN_immediately_stops_retaining() {
        val scene = FakeScene()
        val sessionSlot = FakeSlot("session", scene)
        val handoff = SceneSharedHandoffState<FakeSlot>()

        handoff.commit(sessionSlot, ::isFakeSlotRetainable)
        scene.isClosed = true

        assertNull(handoff.resolveEffective(null, allowRetention = true, isRetainable = ::isFakeSlotRetainable))
    }

    @Test
    fun GIVEN_different_scenes_WHEN_switching_slots_THEN_snaps_without_animation() {
        val firstScene = FakeScene()
        val secondScene = FakeScene()
        val tracker = SceneSharedTransitionTracker()

        tracker.commitSlot("card-1", firstScene)
        tracker.lastDrawnFrame = SceneSharedRenderFrame(
            rect = Rect(52f, 420f, 1028f, 1740f),
            cornerRadiusPx = 90f,
            alpha = 1f,
        )

        val plan = assertIs<SceneSharedTransitionPlan.Snap>(tracker.buildPlan("card-2", secondScene))
        assertEquals("card-2", plan.slotId)
    }

    @Test
    fun GIVEN_scene_switch_from_a_to_b_WHEN_b_not_attached_and_shown_THEN_ready_scene_stays_null_until_both_true() {
        val sceneA = FakeScene()
        val sceneB = FakeScene()
        val readyTracker = SceneSharedReadyTracker()

        val initialReady = readyTracker.resolveReadyScene(
            effectiveScene = sceneA,
            attachedScene = sceneA,
            isEffectiveFrameShown = true,
        )
        assertSame(sceneA, initialReady)
        readyTracker.commit(initialReady)

        // Frame 0 of switch: sceneB is effective, but TextureView still attached to sceneA
        // (even if sceneB has stale isFrameShown = true from an earlier visit).
        val beforeAttach = readyTracker.resolveReadyScene(
            effectiveScene = sceneB,
            attachedScene = sceneA,
            isEffectiveFrameShown = true,
        )
        assertNull(beforeAttach)
        readyTracker.commit(beforeAttach)

        // After attach: sceneB is attached, attachView reset isFrameShown = false.
        val attachedNotShown = readyTracker.resolveReadyScene(
            effectiveScene = sceneB,
            attachedScene = sceneB,
            isEffectiveFrameShown = false,
        )
        assertNull(attachedNotShown)
        readyTracker.commit(attachedNotShown)

        // After first frame presented: attached === sceneB && isFrameShown == true.
        val afterFirstFrame = readyTracker.resolveReadyScene(
            effectiveScene = sceneB,
            attachedScene = sceneB,
            isEffectiveFrameShown = true,
        )
        assertSame(sceneB, afterFirstFrame)
        readyTracker.commit(afterFirstFrame)
        assertSame(sceneB, readyTracker.confirmedReadyScene)
    }

    @Test
    fun GIVEN_same_scene_handoff_through_retained_gap_WHEN_slot_b_mounts_THEN_ready_scene_stays_continuously_ready() {
        val sceneA = FakeScene()
        val slotA = FakeSlot("session", sceneA, allowHandoffRetention = true)
        val slotB = FakeSlot("card", sceneA, allowHandoffRetention = true)
        val handoff = SceneSharedHandoffState<FakeSlot>()
        val readyTracker = SceneSharedReadyTracker()

        val initialSlot = handoff.resolveEffective(slotA, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        val ready1 = readyTracker.resolveReadyScene(initialSlot?.scene, sceneA, isEffectiveFrameShown = true)
        assertSame(sceneA, ready1)
        handoff.commit(slotA, ::isFakeSlotRetainable)
        readyTracker.commit(ready1)

        val retainedSlot = handoff.resolveEffective(null, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        val readyDuringGap = readyTracker.resolveReadyScene(retainedSlot?.scene, sceneA, isEffectiveFrameShown = true)
        assertSame(sceneA, readyDuringGap)
        handoff.commit(null, ::isFakeSlotRetainable)
        readyTracker.commit(readyDuringGap)

        val landedSlot = handoff.resolveEffective(slotB, allowRetention = true, isRetainable = ::isFakeSlotRetainable)
        val readyAfterLanding = readyTracker.resolveReadyScene(landedSlot?.scene, sceneA, isEffectiveFrameShown = true)
        assertSame(sceneA, readyAfterLanding)
    }

    @Test
    fun GIVEN_draw_phase_before_recomposition_WHEN_active_slot_drops_to_null_THEN_retains_frame_only_if_retainable() {
        val hostState = SceneSharedHostState()
        val token = Any()
        val retainedFrame = SceneSharedRenderFrame(
            rect = Rect(0f, 0f, 1080f, 2400f),
            cornerRadiusPx = 0f,
            alpha = 1f,
        )
        val effectiveSlot = SceneSharedSlotEntry(
            slotId = "session-1",
            token = token,
            scene = null,
            isActive = true,
            cornerRadiusPx = 0f,
            frameHeightPixels = 0,
            alpha = 1f,
            overlayKey = null,
            allowHandoffRetention = true,
            transitionGroupKey = null,
            activationSeq = 1L,
        )
        val isRetainable: (SceneSharedSlotEntry) -> Boolean = { slot ->
            slot.allowHandoffRetention && !hostState.isSlotRetentionBlocked(slot.slotId)
        }

        // Unregistered slot (e.g., Session disposed before Card mounted): activeSlot == null, isRetaining still false
        val retainedResult = resolveRenderFrame(
            hostState = hostState,
            effectiveSlot = effectiveSlot,
            isRetaining = false,
            retainedFrame = retainedFrame,
            plan = SceneSharedTransitionPlan.Snap("session-1"),
            progress = 1f,
            isRetainable = isRetainable,
        )
        assertEquals(retainedFrame, retainedResult)

        // Registered with isActive = false, allowHandoffRetention = false (pager swipe): retention blocked -> null
        hostState.upsertSlot(
            slotId = effectiveSlot.slotId,
            token = token,
            scene = null,
            isActive = false,
            cornerRadiusPx = 0f,
            frameHeightPixels = 0,
            alpha = 1f,
            overlayKey = null,
            allowHandoffRetention = false,
        )
        val blockedResult = resolveRenderFrame(
            hostState = hostState,
            effectiveSlot = effectiveSlot,
            isRetaining = false,
            retainedFrame = retainedFrame,
            plan = SceneSharedTransitionPlan.Snap("session-1"),
            progress = 1f,
            isRetainable = isRetainable,
        )
        assertNull(blockedResult)
    }

    @Test
    fun GIVEN_pager_drag_WHEN_resolving_viewport_crop_THEN_freezes_previous_crop_and_unfreezes_when_settled() {
        val hostSize = IntSize(1080, 2400)
        val restingCrop = SceneViewportCrop(width = 992, height = 1344)
        val shrunkDragRect = Rect(120f, 520f, 960f, 1540f)

        val duringDrag = resolveSharedViewportCrop(
            isRetaining = false,
            allowHandoffRetention = false,
            targetRect = shrunkDragRect,
            hostSize = hostSize,
            isAnimating = false,
            previousCrop = restingCrop,
        )
        assertEquals(restingCrop, duringDrag)

        val duringRetention = resolveSharedViewportCrop(
            isRetaining = true,
            allowHandoffRetention = false,
            targetRect = shrunkDragRect,
            hostSize = hostSize,
            isAnimating = false,
            previousCrop = restingCrop,
        )
        assertEquals(SceneViewportCrop(width = 0, height = 0), duringRetention)

        val afterSettled = resolveSharedViewportCrop(
            isRetaining = false,
            allowHandoffRetention = true,
            targetRect = shrunkDragRect,
            hostSize = hostSize,
            isAnimating = false,
            previousCrop = restingCrop,
        )
        assertEquals(SceneViewportCrop(width = 864, height = 1040), afterSettled)
    }

    @Test
    fun GIVEN_same_scene_with_different_transition_group_keys_WHEN_switching_slots_THEN_snaps_without_animation() {
        val sharedScene = FakeScene()
        val tracker = SceneSharedTransitionTracker()

        tracker.commitSlot(
            slotId = "card-1",
            scene = sharedScene,
            transitionGroupKey = "group-1",
        )
        tracker.lastDrawnFrame = SceneSharedRenderFrame(
            rect = Rect(52f, 420f, 1028f, 1740f),
            cornerRadiusPx = 90f,
            alpha = 1f,
        )

        val plan = assertIs<SceneSharedTransitionPlan.Snap>(
            tracker.buildPlan(
                slotId = "card-2",
                scene = sharedScene,
                transitionGroupKey = "group-2",
            ),
        )
        assertEquals("card-2", plan.slotId)
    }

    @Test
    fun GIVEN_same_scene_with_same_transition_group_key_WHEN_switching_slots_THEN_animates_from_last_frame() {
        val sharedScene = FakeScene()
        val tracker = SceneSharedTransitionTracker()
        val cardFrame = SceneSharedRenderFrame(
            rect = Rect(52f, 420f, 1028f, 1740f),
            cornerRadiusPx = 90f,
            alpha = 1f,
        )

        tracker.commitSlot(
            slotId = "card-1",
            scene = sharedScene,
            transitionGroupKey = "group-1",
        )
        tracker.lastDrawnFrame = cardFrame

        val plan = assertIs<SceneSharedTransitionPlan.Animate>(
            tracker.buildPlan(
                slotId = "session-1",
                scene = sharedScene,
                transitionGroupKey = "group-1",
            ),
        )
        assertEquals("session-1", plan.toSlotId)
        assertEquals(cardFrame, plan.from)
    }

    @Test
    fun GIVEN_ready_scene_WHEN_frame_hidden_or_group_changes_THEN_clears_until_reshown() {
        val sharedScene = FakeScene()
        val readyTracker = SceneSharedReadyTracker()

        val initialReady = readyTracker.resolveReadyScene(
            effectiveScene = sharedScene,
            attachedScene = sharedScene,
            isEffectiveFrameShown = true,
            transitionGroupKey = "group-1",
        )
        assertSame(sharedScene, initialReady)
        readyTracker.commit(initialReady, transitionGroupKey = "group-1")

        val whileHidden = readyTracker.resolveReadyScene(
            effectiveScene = sharedScene,
            attachedScene = sharedScene,
            isEffectiveFrameShown = false,
            transitionGroupKey = "group-1",
        )
        assertNull(whileHidden)

        val onGroupChange = readyTracker.resolveReadyScene(
            effectiveScene = sharedScene,
            attachedScene = sharedScene,
            isEffectiveFrameShown = true,
            transitionGroupKey = "group-2",
        )
        assertNull(onGroupChange)
        readyTracker.commit(onGroupChange, transitionGroupKey = "group-2")
        assertNull(readyTracker.confirmedReadyScene)

        val stillHiddenForGroup2 = readyTracker.resolveReadyScene(
            effectiveScene = sharedScene,
            attachedScene = sharedScene,
            isEffectiveFrameShown = false,
            transitionGroupKey = "group-2",
        )
        assertNull(stillHiddenForGroup2)

        val readyForGroup2 = readyTracker.resolveReadyScene(
            effectiveScene = sharedScene,
            attachedScene = sharedScene,
            isEffectiveFrameShown = true,
            transitionGroupKey = "group-2",
        )
        assertSame(sharedScene, readyForGroup2)
        readyTracker.commit(readyForGroup2, transitionGroupKey = "group-2")
        assertSame(sharedScene, readyTracker.confirmedReadyScene)
    }
}
