package ru.astrainteractive.scenekit.compose.scene.shared.model

internal sealed interface SceneSharedTransitionPlan {
    data class Snap(
        val slotId: Any?,
    ) : SceneSharedTransitionPlan

    data class Animate(
        val toSlotId: Any,
        val from: SceneSharedRenderFrame,
    ) : SceneSharedTransitionPlan
}
