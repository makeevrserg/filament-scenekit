package ru.astrainteractive.scenekit.compose.scene.shared.util

import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedRenderFrame
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedTransitionPlan

internal class SceneSharedTransitionTracker {
    private var previousSlotId: Any? = null
    private var previousScene: Any? = null
    private var previousTransitionGroupKey: Any? = null

    var lastDrawnFrame: SceneSharedRenderFrame? = null

    fun buildPlan(
        slotId: Any?,
        scene: Any?,
        transitionGroupKey: Any? = null,
    ): SceneSharedTransitionPlan {
        val fromFrame = lastDrawnFrame
        val isSharedTransition = slotId != null &&
            previousSlotId != null &&
            slotId != previousSlotId &&
            scene != null &&
            scene === previousScene &&
            transitionGroupKey == previousTransitionGroupKey &&
            fromFrame != null
        return if (isSharedTransition) {
            SceneSharedTransitionPlan.Animate(
                toSlotId = slotId,
                from = fromFrame,
            )
        } else {
            SceneSharedTransitionPlan.Snap(slotId = slotId)
        }
    }

    fun commitSlot(
        slotId: Any?,
        scene: Any?,
        transitionGroupKey: Any? = null,
    ) {
        previousSlotId = slotId
        previousScene = scene
        previousTransitionGroupKey = transitionGroupKey
        if (slotId == null || scene == null) lastDrawnFrame = null
    }
}
