package ru.astrainteractive.scenekit.sample.compose.shared.meadow.composable

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.input.pointer.util.addPointerInputChange
import androidx.compose.ui.unit.Dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.memory.MeadowMemory
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowFrame
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowState
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.model.MeadowTouch
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.buildBindings
import ru.astrainteractive.scenekit.sample.compose.shared.meadow.util.isAnimating
import kotlin.math.PI
import kotlin.random.Random
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.nanoseconds

private val LongestStep = 50.milliseconds

private fun PointerInputScope.buildMeadowFrame(frameHeight: Dp, memory: MeadowMemory): MeadowFrame {
    return MeadowFrame(
        width = size.width.toFloat(),
        height = size.height.toFloat(),
        frameHeight = frameHeight.toPx().coerceAtLeast(size.height.toFloat()),
        density = density,
        camera = memory.state.value.cameraTilt,
        playedTime = memory.clock.computePlayedTime()
    )
}

private suspend fun AwaitPointerEventScope.trackMeadowTouch(memory: MeadowMemory, down: PointerInputChange): Offset? {
    val velocityTracker = VelocityTracker()
    velocityTracker.addPointerInputChange(down)
    while (true) {
        val change = awaitPointerEvent().changes.firstOrNull { candidate -> candidate.id == down.id } ?: return null
        val isCancelled = !change.pressed && change.isConsumed
        if (isCancelled) return null
        velocityTracker.addPointerInputChange(change)
        if (change.pressed) memory.move(change.position, viewConfiguration.touchSlop)
        val touch = memory.state.value.touch ?: return null
        if (touch is MeadowTouch.Carry && touch.travel >= viewConfiguration.touchSlop) change.consume()
        if (!change.pressed) {
            val velocity = velocityTracker.calculateVelocity()
            return Offset(velocity.x, velocity.y)
        }
    }
}

private suspend fun PointerInputScope.detectMeadowTouches(
    memory: MeadowMemory,
    isPlaying: StateFlow<Boolean>,
    frameHeight: Dp
) {
    awaitEachGesture {
        val down = awaitFirstDown()
        if (!isPlaying.value) return@awaitEachGesture
        memory.press(buildMeadowFrame(frameHeight, memory), down.position)
        if (memory.state.value.touch == null) return@awaitEachGesture
        var releaseVelocity: Offset? = null
        try {
            releaseVelocity = trackMeadowTouch(memory, down)
        } finally {
            memory.release(releaseVelocity, Random.nextFloat() * 2f * PI.toFloat())
        }
    }
}

@Composable
private fun MeadowClockEffectComposable(scene: SceneKitScene, memory: MeadowMemory) {
    val lifecycleOwner = LocalLifecycleOwner.current
    LaunchedEffect(
        scene,
        memory,
        lifecycleOwner
    ) {
        val isRunningFlow = combine(
            scene.isPlaying,
            scene.isVisible
        ) { isPlaying, isVisible -> isPlaying && isVisible }
        lifecycleOwner.repeatOnLifecycle(Lifecycle.State.STARTED) {
            isRunningFlow
                .distinctUntilChanged()
                .collectLatest { isRunning -> if (isRunning) memory.clock.trackPlaying() }
        }
    }
}

@Composable
private fun MeadowTiltEffectComposable(scene: SceneKitScene, memory: MeadowMemory) {
    val poseSource = rememberMeadowPoseSource()
    val lifecycleOwner = LocalLifecycleOwner.current
    LaunchedEffect(
        scene,
        memory,
        poseSource,
        lifecycleOwner
    ) {
        lifecycleOwner.repeatOnLifecycle(Lifecycle.State.STARTED) {
            scene.isPlaying.collectLatest { isPlaying ->
                if (isPlaying) poseSource.poses.collect(memory::tilt)
            }
        }
    }
}

@Composable
internal fun MeadowTouchComposable(
    scene: SceneKitScene,
    memory: MeadowMemory,
    frameHeight: Dp,
    modifier: Modifier = Modifier
) {
    LaunchedEffect(
        scene,
        memory
    ) {
        var shown: MeadowState? = null
        memory.state.collect { meadow ->
            scene.setBindings(meadow.buildBindings(shown))
            shown = meadow
        }
    }
    LaunchedEffect(
        scene,
        memory
    ) {
        val isRunningFlow = combine(
            scene.isPlaying,
            memory.state
        ) { isPlaying, meadow -> isPlaying && meadow.isAnimating() }
        isRunningFlow
            .distinctUntilChanged()
            .collectLatest { isRunning ->
                if (!isRunning) return@collectLatest
                var previousNanos = withFrameNanos { frameNanos -> frameNanos }
                while (true) {
                    val currentNanos = withFrameNanos { frameNanos -> frameNanos }
                    val step = currentNanos.minus(previousNanos).nanoseconds
                    memory.advance(step.coerceAtMost(LongestStep))
                    previousNanos = currentNanos
                }
            }
    }
    MeadowClockEffectComposable(scene, memory)
    MeadowTiltEffectComposable(scene, memory)
    Box(
        modifier = modifier
            .fillMaxSize()
            .pointerInput(
                scene,
                memory,
                frameHeight
            ) {
                detectMeadowTouches(
                    memory = memory,
                    isPlaying = scene.isPlaying,
                    frameHeight = frameHeight
                )
            }
    )
}
