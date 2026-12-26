package ru.astrainteractive.scenekit.compose.scene.shared

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSpecified
import ru.astrainteractive.scenekit.compose.scene.composable.SceneKitSceneComposable
import ru.astrainteractive.scenekit.core.filament.SceneKitScene

private const val FULL_FRAME_HEIGHT = 0

@Composable
public fun SceneSharedSlotComposable(
    slotId: Any,
    scene: SceneKitScene?,
    isActive: Boolean,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = 0.dp,
    frameHeight: Dp = Dp.Unspecified,
    alpha: Float = 1f,
    overlayKey: Any? = null,
    allowHandoffRetention: Boolean = true,
    transitionGroupKey: Any? = null,
) {
    val hostState = LocalSceneSharedHost.current
    if (hostState == null) {
        SceneKitSceneComposable(
            scene = scene,
            modifier = modifier,
            frameHeight = frameHeight,
        )
        return
    }
    val density = LocalDensity.current
    val cornerRadiusPx = with(density) { cornerRadius.toPx() }
    val frameHeightPixels = if (frameHeight.isSpecified) {
        with(density) { frameHeight.roundToPx() }
    } else {
        FULL_FRAME_HEIGHT
    }
    val token = remember { Any() }
    DisposableEffect(hostState, slotId, token) {
        onDispose { hostState.unregisterSlot(slotId, token) }
    }
    SideEffect {
        hostState.upsertSlot(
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
        )
    }
    Box(
        modifier = modifier.onGloballyPositioned { coordinates ->
            hostState.updateSlotCoordinates(
                slotId = slotId,
                token = token,
                coordinates = coordinates,
            )
        },
    )
}
