package com.flipperdevices.scenekit.compose.scene.composable

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.isSpecified
import com.flipperdevices.scenekit.compose.scene.model.SceneDrawMode
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

private const val PAUSED_FRAMES = 2
private const val FULL_FRAME_HEIGHT = 0

private fun observeHidden(scene: SceneKitScene): Flow<Boolean> {
    return combine(scene.isVisible, scene.renderSettings) { isVisible, settings ->
        settings.renderOnlyVisible && !isVisible
    }
}

private fun selectDrawMode(
    isPlaying: Boolean,
    isFrameShown: Boolean,
    failure: Throwable?,
    isClosed: Boolean,
    isHidden: Boolean,
): SceneDrawMode {
    val canDraw = failure == null && !isClosed
    val isWaitingForFirstFrame = canDraw && !isFrameShown
    return when {
        canDraw && isHidden -> SceneDrawMode.IDLE
        isPlaying || isWaitingForFirstFrame -> SceneDrawMode.EVERY_FRAME
        else -> SceneDrawMode.SETTLE
    }
}

private suspend fun drawFrames(scene: SceneKitScene, mode: SceneDrawMode) {
    when (mode) {
        SceneDrawMode.EVERY_FRAME -> while (true) {
            val frameTimeNanos = withFrameNanos { frameTimeNanos ->
                scene.advance(frameTimeNanos)
                frameTimeNanos
            }
            delay(scene.computeFrameWait(frameTimeNanos))
        }

        SceneDrawMode.SETTLE -> repeat(PAUSED_FRAMES) {
            withFrameNanos(scene::advance)
        }

        SceneDrawMode.IDLE -> Unit
    }
}

@Composable
public fun SceneKitSceneView(
    scene: SceneKitScene?,
    modifier: Modifier = Modifier,
    frameHeight: Dp = Dp.Unspecified,
) {
    scene?.let { current -> SceneFrameLoop(current) }
    val density = LocalDensity.current
    val frameHeightPixels = if (frameHeight.isSpecified) {
        with(density) { frameHeight.roundToPx() }
    } else {
        FULL_FRAME_HEIGHT
    }
    var isVisible by remember { mutableStateOf(true) }
    SceneSurface(
        scene = scene,
        frameHeightPixels = frameHeightPixels,
        isVisible = isVisible,
        modifier = modifier.onGloballyPositioned { coordinates -> isVisible = !coordinates.boundsInWindow().isEmpty },
    )
}

@Composable
private fun SceneFrameLoop(scene: SceneKitScene) {
    val frameContext = rememberSceneFrameContext(scene)
    val refreshRates = rememberDisplayRefreshRates()
    LaunchedEffect(scene, refreshRates) {
        refreshRates.collect(scene::setDisplayRefreshRate)
    }
    LaunchedEffect(scene, frameContext) {
        withContext(frameContext) {
            combine(
                scene.isPlaying,
                scene.isFrameShown,
                scene.failure,
                scene.isClosed,
                observeHidden(scene),
                ::selectDrawMode,
            ).distinctUntilChanged().collectLatest { mode -> drawFrames(scene, mode) }
        }
    }
}

@Composable
internal expect fun rememberSceneFrameContext(scene: SceneKitScene): CoroutineContext

@Composable
internal expect fun rememberDisplayRefreshRates(): Flow<Float>

@Composable
internal expect fun SceneSurface(scene: SceneKitScene?, frameHeightPixels: Int, isVisible: Boolean, modifier: Modifier)
