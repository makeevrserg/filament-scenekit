package ru.astrainteractive.scenekit.compose.scene.composable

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
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.withContext
import ru.astrainteractive.scenekit.compose.scene.model.SceneDrawMode
import ru.astrainteractive.scenekit.compose.scene.util.observeSceneHidden
import ru.astrainteractive.scenekit.compose.scene.util.selectDrawMode
import ru.astrainteractive.scenekit.core.filament.SceneKitScene

private const val PAUSED_FRAMES = 2
private const val FULL_FRAME_HEIGHT = 0

private suspend fun runFrameLoop(scene: SceneKitScene, mode: SceneDrawMode) {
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
internal fun SceneFrameLoopComposable(scene: SceneKitScene) {
    val frameContext = rememberSceneFrameContext(scene)
    val refreshRates = rememberDisplayRefreshRates()
    LaunchedEffect(
        scene,
        refreshRates,
    ) {
        refreshRates.collect(scene::setDisplayRefreshRate)
    }
    LaunchedEffect(
        scene,
        frameContext,
    ) {
        withContext(frameContext) {
            combine(
                scene.isPlaying,
                scene.isFrameShown,
                scene.failure,
                scene.isClosed,
                observeSceneHidden(scene),
                ::selectDrawMode,
            )
                .distinctUntilChanged()
                .collectLatest { mode -> runFrameLoop(scene, mode) }
        }
    }
}

@Composable
public fun SceneKitSceneComposable(
    scene: SceneKitScene?,
    modifier: Modifier = Modifier,
    frameHeight: Dp = Dp.Unspecified,
) {
    scene?.let { current -> SceneFrameLoopComposable(current) }
    val density = LocalDensity.current
    val frameHeightPixels = if (frameHeight.isSpecified) {
        with(density) { frameHeight.roundToPx() }
    } else {
        FULL_FRAME_HEIGHT
    }
    var isVisible by remember { mutableStateOf(true) }
    SceneSurfaceComposable(
        scene = scene,
        frameHeightPixels = frameHeightPixels,
        isVisible = isVisible,
        modifier = modifier.onGloballyPositioned { coordinates -> isVisible = !coordinates.boundsInWindow().isEmpty },
    )
}
