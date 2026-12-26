package ru.astrainteractive.scenekit.compose.scene.shared

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull
import ru.astrainteractive.scenekit.compose.scene.composable.SceneFrameLoopComposable
import ru.astrainteractive.scenekit.compose.scene.composable.SceneSurfaceComposable
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedSlotEntry
import ru.astrainteractive.scenekit.compose.scene.shared.model.SceneSharedTransitionPlan
import ru.astrainteractive.scenekit.compose.scene.shared.util.RoundedRectClipShape
import ru.astrainteractive.scenekit.compose.scene.shared.util.SceneSharedHandoffState
import ru.astrainteractive.scenekit.compose.scene.shared.util.SceneSharedReadyTracker
import ru.astrainteractive.scenekit.compose.scene.shared.util.SceneSharedTransitionTracker
import ru.astrainteractive.scenekit.compose.scene.shared.util.ViewportCropHolder
import ru.astrainteractive.scenekit.compose.scene.shared.util.resolveRenderFrame
import ru.astrainteractive.scenekit.compose.scene.shared.util.resolveSharedViewportCrop
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.model.SceneViewportCrop

private const val DEFAULT_TRANSITION_DURATION_MILLIS = 400
private const val DEFAULT_HANDOFF_RETENTION_MILLIS = 350L
private const val FULL_FRAME_HEIGHT = 0

private fun isSlotRetainable(
    hostState: SceneSharedHostState,
    slot: SceneSharedSlotEntry,
): Boolean {
    val scene = slot.scene
    val isBlocked = hostState.isSlotRetentionBlocked(slot.slotId)
    return slot.allowHandoffRetention && !isBlocked && scene != null && !scene.isClosed.value
}

@Composable
private fun SceneSharedClippedSurfaceComposable(
    hostState: SceneSharedHostState,
    effectiveSlot: SceneSharedSlotEntry?,
    isRetaining: Boolean,
    isSceneReady: Boolean,
    tracker: SceneSharedTransitionTracker,
    transitionPlan: SceneSharedTransitionPlan,
    animatable: Animatable<Float, AnimationVector1D>,
    isHostVisible: Boolean,
    surfaceModifier: @Composable (overlayKey: Any?) -> Modifier,
    onSceneAttached: (SceneKitScene?) -> Unit,
) {
    val cropHolder = remember { ViewportCropHolder() }
    val viewportCrop by remember(hostState, isRetaining, transitionPlan, animatable) {
        derivedStateOf {
            if (isRetaining) {
                val fullScreen = SceneViewportCrop(width = 0, height = 0)
                cropHolder.value = fullScreen
                return@derivedStateOf fullScreen
            }
            val slot = hostState.activeSlot
            val allowRetention = slot?.allowHandoffRetention ?: true
            if (!allowRetention) return@derivedStateOf cropHolder.value
            val isAnimating = transitionPlan is SceneSharedTransitionPlan.Animate && animatable.value < 1f
            val bounds = slot?.let { current -> hostState.readBounds(current.slotId) }
            val resolved = resolveSharedViewportCrop(
                isRetaining = false,
                allowHandoffRetention = true,
                targetRect = bounds,
                hostSize = hostState.hostSize,
                isAnimating = isAnimating,
                previousCrop = cropHolder.value,
            )
            cropHolder.value = resolved
            resolved
        }
    }
    val isSurfaceVisible by remember(hostState, isRetaining, transitionPlan, isHostVisible) {
        derivedStateOf {
            if (!isHostVisible) return@derivedStateOf false
            if (isRetaining) return@derivedStateOf true
            val slot = hostState.activeSlot
            if (slot?.scene == null) return@derivedStateOf false
            val bounds = hostState.readBounds(slot.slotId)
            when (transitionPlan) {
                is SceneSharedTransitionPlan.Animate -> true
                is SceneSharedTransitionPlan.Snap -> bounds == null || !bounds.isEmpty
            }
        }
    }
    Box(
        modifier = Modifier
            .fillMaxSize()
            .then(surfaceModifier(effectiveSlot?.overlayKey.takeIf { isSceneReady }))
            .graphicsLayer {
                val frame = resolveRenderFrame(
                    hostState = hostState,
                    effectiveSlot = effectiveSlot,
                    isRetaining = isRetaining,
                    retainedFrame = tracker.lastDrawnFrame,
                    plan = transitionPlan,
                    progress = animatable.value,
                    isRetainable = { slot -> isSlotRetainable(hostState, slot) },
                )
                if (frame == null || frame.rect.isEmpty) {
                    clip = false
                    alpha = 0f
                } else {
                    tracker.lastDrawnFrame = frame
                    clip = true
                    shape = RoundedRectClipShape(
                        rect = frame.rect,
                        cornerRadiusPx = frame.cornerRadiusPx,
                    )
                    alpha = if (isSceneReady) frame.alpha.coerceIn(0f, 1f) else 0f
                }
            },
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer {
                    val frame = resolveRenderFrame(
                        hostState = hostState,
                        effectiveSlot = effectiveSlot,
                        isRetaining = isRetaining,
                        retainedFrame = tracker.lastDrawnFrame,
                        plan = transitionPlan,
                        progress = animatable.value,
                        isRetainable = { slot -> isSlotRetainable(hostState, slot) },
                    )
                    val hostSize = hostState.hostSize
                    if (frame != null && hostSize.width > 0 && hostSize.height > 0) {
                        translationX = frame.rect.center.x - hostSize.width / 2f
                        translationY = frame.rect.center.y - hostSize.height / 2f
                    } else {
                        translationX = 0f
                        translationY = 0f
                    }
                },
        ) {
            SceneSurfaceComposable(
                scene = effectiveSlot?.scene,
                frameHeightPixels = effectiveSlot?.frameHeightPixels ?: FULL_FRAME_HEIGHT,
                isVisible = isSurfaceVisible,
                modifier = Modifier.fillMaxSize(),
                viewportCropWidth = viewportCrop.width,
                viewportCropHeight = viewportCrop.height,
                onSceneAttached = onSceneAttached,
            )
        }
    }
}

@Composable
private fun SceneSharedAnimationEffectComposable(
    hostState: SceneSharedHostState,
    transitionPlan: SceneSharedTransitionPlan,
    animatable: Animatable<Float, AnimationVector1D>,
    transitionDurationMillis: Int,
) {
    LaunchedEffect(transitionPlan, transitionDurationMillis) {
        if (transitionPlan !is SceneSharedTransitionPlan.Animate) return@LaunchedEffect
        snapshotFlow { hostState.readBounds(transitionPlan.toSlotId) }
            .filterNotNull()
            .first()
        if (transitionDurationMillis <= 0) {
            animatable.snapTo(1f)
        } else {
            animatable.animateTo(
                targetValue = 1f,
                animationSpec = tween(
                    durationMillis = transitionDurationMillis,
                    easing = FastOutSlowInEasing,
                ),
            )
        }
    }
}

@Composable
private fun SceneSharedHandoffTimeoutEffectComposable(
    retainedSlot: SceneSharedSlotEntry?,
    handoffRetentionMillis: Long,
    handoffState: SceneSharedHandoffState<SceneSharedSlotEntry>,
) {
    LaunchedEffect(retainedSlot, handoffRetentionMillis) {
        val retainedScene = retainedSlot?.scene ?: return@LaunchedEffect
        withTimeoutOrNull(handoffRetentionMillis) {
            retainedScene.isClosed.first { closed -> closed }
        }
        handoffState.expire()
    }
}

@Composable
private fun SceneSharedSurfaceLayerComposable(
    hostState: SceneSharedHostState,
    isHostVisible: Boolean,
    transitionDurationMillis: Int,
    handoffRetentionMillis: Long,
    surfaceModifier: @Composable (overlayKey: Any?) -> Modifier,
) {
    val activeSlot = hostState.activeSlot
    val handoffState = remember { SceneSharedHandoffState<SceneSharedSlotEntry>() }
    val effectiveSlot = handoffState.resolveEffective(
        active = activeSlot,
        allowRetention = handoffRetentionMillis > 0L,
        isRetainable = { slot -> isSlotRetainable(hostState, slot) },
    )
    val isRetaining = activeSlot == null && effectiveSlot != null
    val effectiveScene = effectiveSlot?.scene
    val effectiveSlotId = effectiveSlot?.slotId
    val effectiveGroupKey = effectiveSlot?.transitionGroupKey
    var attachedScene by remember { mutableStateOf<SceneKitScene?>(null) }
    val readyTracker = remember { SceneSharedReadyTracker() }
    val isEffectiveFrameShown = if (effectiveScene != null) {
        effectiveScene.isFrameShown.collectAsState().value && effectiveScene.isFrameShown.value
    } else {
        false
    }
    val readyScene = readyTracker.resolveReadyScene(
        effectiveScene = effectiveScene,
        attachedScene = attachedScene,
        isEffectiveFrameShown = isEffectiveFrameShown,
        transitionGroupKey = effectiveGroupKey,
    ) as? SceneKitScene
    val readySlotId = effectiveSlotId.takeIf { readyScene != null && readyScene === effectiveScene }
    val tracker = remember { SceneSharedTransitionTracker() }
    val transitionPlan = remember(effectiveSlotId, effectiveScene, effectiveGroupKey) {
        tracker.buildPlan(
            slotId = effectiveSlotId,
            scene = effectiveScene,
            transitionGroupKey = effectiveGroupKey,
        )
    }
    SideEffect {
        handoffState.commit(
            active = activeSlot,
            isRetainable = { slot -> isSlotRetainable(hostState, slot) },
        )
        tracker.commitSlot(
            slotId = effectiveSlotId,
            scene = effectiveScene,
            transitionGroupKey = effectiveGroupKey,
        )
        readyTracker.commit(
            readyScene = readyScene,
            transitionGroupKey = effectiveGroupKey,
        )
        if (hostState.activeReadyScene !== readyScene) hostState.activeReadyScene = readyScene
        if (hostState.activeReadySlotId != readySlotId) hostState.activeReadySlotId = readySlotId
    }
    SceneSharedHandoffTimeoutEffectComposable(
        retainedSlot = if (isRetaining) effectiveSlot else null,
        handoffRetentionMillis = handoffRetentionMillis,
        handoffState = handoffState,
    )
    val animatable = remember(transitionPlan) {
        Animatable(if (transitionPlan is SceneSharedTransitionPlan.Animate) 0f else 1f)
    }
    SceneSharedAnimationEffectComposable(
        hostState = hostState,
        transitionPlan = transitionPlan,
        animatable = animatable,
        transitionDurationMillis = transitionDurationMillis,
    )
    effectiveScene?.let { scene -> SceneFrameLoopComposable(scene) }
    val onSceneAttached = remember {
        { scene: SceneKitScene? -> if (attachedScene !== scene) attachedScene = scene }
    }
    SceneSharedClippedSurfaceComposable(
        hostState = hostState,
        effectiveSlot = effectiveSlot,
        isRetaining = isRetaining,
        isSceneReady = readyScene != null && readyScene === effectiveScene,
        tracker = tracker,
        transitionPlan = transitionPlan,
        animatable = animatable,
        isHostVisible = isHostVisible,
        surfaceModifier = surfaceModifier,
        onSceneAttached = onSceneAttached,
    )
}

@Composable
public fun SceneSharedTransitionHost(
    modifier: Modifier = Modifier,
    transitionDurationMillis: Int = DEFAULT_TRANSITION_DURATION_MILLIS,
    surfaceModifier: @Composable (overlayKey: Any?) -> Modifier = { Modifier },
    handoffRetentionMillis: Long = DEFAULT_HANDOFF_RETENTION_MILLIS,
    content: @Composable () -> Unit,
) {
    val hostState = remember { SceneSharedHostState() }
    var isHostVisible by remember { mutableStateOf(true) }
    Box(
        modifier = modifier.onGloballyPositioned { coordinates ->
            hostState.updateHostCoordinates(coordinates)
            isHostVisible = !coordinates.boundsInWindow().isEmpty
        },
    ) {
        SceneSharedSurfaceLayerComposable(
            hostState = hostState,
            isHostVisible = isHostVisible,
            transitionDurationMillis = transitionDurationMillis,
            handoffRetentionMillis = handoffRetentionMillis,
            surfaceModifier = surfaceModifier,
        )
        CompositionLocalProvider(LocalSceneSharedHost provides hostState) {
            content()
        }
    }
}
