package ru.astrainteractive.scenekit.compose.scene.composable

import android.os.Handler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.PausableMonotonicFrameClock
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import kotlinx.coroutines.android.asCoroutineDispatcher
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import ru.astrainteractive.scenekit.compose.scene.clock.LooperFrameClock
import ru.astrainteractive.scenekit.compose.scene.util.asDisplayRefreshRateFlow
import ru.astrainteractive.scenekit.core.filament.SceneKitScene
import ru.astrainteractive.scenekit.core.filament.renderLooper
import kotlin.coroutines.CoroutineContext

@Composable
internal actual fun rememberSceneFrameContext(scene: SceneKitScene): CoroutineContext {
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val frameClock = remember(
        scene,
        lifecycle,
    ) {
        PausableMonotonicFrameClock(LooperFrameClock()).apply { pause() }
    }
    LaunchedEffect(
        frameClock,
        lifecycle,
    ) {
        lifecycle.currentStateFlow
            .map { state -> state.isAtLeast(Lifecycle.State.STARTED) }
            .distinctUntilChanged()
            .collect { isStarted -> if (isStarted) frameClock.resume() else frameClock.pause() }
    }
    return remember(frameClock) { frameClock + Handler(scene.renderLooper).asCoroutineDispatcher().immediate }
}

@Composable
internal actual fun rememberDisplayRefreshRates(): Flow<Float> {
    val view = LocalView.current
    return remember(view) { view.asDisplayRefreshRateFlow() }
}
