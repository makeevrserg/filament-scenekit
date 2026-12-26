package ru.astrainteractive.scenekit.compose.scene.shared.model

import ru.astrainteractive.scenekit.core.filament.SceneKitScene

internal data class SceneSharedSlotEntry(
    val slotId: Any,
    val token: Any,
    val scene: SceneKitScene?,
    val isActive: Boolean,
    val cornerRadiusPx: Float,
    val frameHeightPixels: Int,
    val alpha: Float,
    val overlayKey: Any?,
    val allowHandoffRetention: Boolean,
    val transitionGroupKey: Any?,
    val activationSeq: Long,
)
