package ru.astrainteractive.scenekit.compose.scene.shared.util

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.unit.IntSize
import ru.astrainteractive.scenekit.compose.scene.shared.SceneSharedHostState
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedRenderFrame
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedSlotEntry
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedTransitionPlan
import ru.astrainteractive.scenekit.core.model.SceneViewportCrop
import kotlin.math.roundToInt

private const val CROP_THRESHOLD_PX = 2f
private const val CROP_PADDING_PX = 16
private const val CROP_QUANTIZATION_PX = 16

private fun quantizeCropDimension(rawSize: Float, hostDimension: Int): Int {
    val padded = rawSize.roundToInt() + CROP_PADDING_PX
    val quantized = ((padded + CROP_QUANTIZATION_PX - 1) / CROP_QUANTIZATION_PX) * CROP_QUANTIZATION_PX
    return if (quantized >= hostDimension) 0 else quantized.coerceAtLeast(1)
}

internal fun selectActiveSharedSlot(slots: Collection<SceneSharedSlotEntry>): SceneSharedSlotEntry? {
    return slots
        .filter(SceneSharedSlotEntry::isActive)
        .maxByOrNull(SceneSharedSlotEntry::activationSeq)
}

internal fun computeSharedViewportCrop(
    targetRect: Rect?,
    hostSize: IntSize,
    isAnimating: Boolean,
): SceneViewportCrop {
    val hasHost = hostSize.width > 0 && hostSize.height > 0
    if (isAnimating || targetRect == null || targetRect.isEmpty || !hasHost) {
        return SceneViewportCrop(width = 0, height = 0)
    }
    val isSmaller = targetRect.width < hostSize.width - CROP_THRESHOLD_PX ||
        targetRect.height < hostSize.height - CROP_THRESHOLD_PX
    if (!isSmaller) return SceneViewportCrop(width = 0, height = 0)
    return SceneViewportCrop(
        width = quantizeCropDimension(targetRect.width, hostSize.width),
        height = quantizeCropDimension(targetRect.height, hostSize.height),
    )
}

internal fun resolveSharedViewportCrop(
    isRetaining: Boolean,
    allowHandoffRetention: Boolean,
    targetRect: Rect?,
    hostSize: IntSize,
    isAnimating: Boolean,
    previousCrop: SceneViewportCrop,
): SceneViewportCrop {
    if (isRetaining) return SceneViewportCrop(width = 0, height = 0)
    if (!allowHandoffRetention) return previousCrop
    return computeSharedViewportCrop(
        targetRect = targetRect,
        hostSize = hostSize,
        isAnimating = isAnimating,
    )
}

internal fun lerpFloat(start: Float, stop: Float, fraction: Float): Float {
    return start + (stop - start) * fraction
}

internal fun interpolateRect(from: Rect, to: Rect, fraction: Float): Rect {
    val clamped = fraction.coerceIn(0f, 1f)
    return Rect(
        left = lerpFloat(from.left, to.left, clamped),
        top = lerpFloat(from.top, to.top, clamped),
        right = lerpFloat(from.right, to.right, clamped),
        bottom = lerpFloat(from.bottom, to.bottom, clamped),
    )
}

internal fun resolveRenderFrame(
    hostState: SceneSharedHostState,
    effectiveSlot: SceneSharedSlotEntry?,
    isRetaining: Boolean,
    retainedFrame: SceneSharedRenderFrame?,
    plan: SceneSharedTransitionPlan,
    progress: Float,
    isRetainable: (SceneSharedSlotEntry) -> Boolean,
): SceneSharedRenderFrame? {
    if (isRetaining) return retainedFrame
    val activeSlot = hostState.activeSlot
    if (activeSlot == null) {
        val canRetain = effectiveSlot != null && isRetainable.invoke(effectiveSlot)
        return if (canRetain) retainedFrame else null
    }
    if (activeSlot.scene == null) return null
    val targetBounds = hostState.readBounds(activeSlot.slotId)
    return when (plan) {
        is SceneSharedTransitionPlan.Snap -> {
            if (targetBounds == null) {
                if (activeSlot.slotId == effectiveSlot?.slotId) retainedFrame else null
            } else {
                SceneSharedRenderFrame(
                    rect = targetBounds,
                    cornerRadiusPx = activeSlot.cornerRadiusPx,
                    alpha = activeSlot.alpha,
                )
            }
        }
        is SceneSharedTransitionPlan.Animate -> {
            if (targetBounds == null) {
                plan.from
            } else {
                val fraction = progress.coerceIn(0f, 1f)
                SceneSharedRenderFrame(
                    rect = interpolateRect(plan.from.rect, targetBounds, fraction),
                    cornerRadiusPx = lerpFloat(plan.from.cornerRadiusPx, activeSlot.cornerRadiusPx, fraction),
                    alpha = lerpFloat(plan.from.alpha, activeSlot.alpha, fraction),
                )
            }
        }
    }
}
