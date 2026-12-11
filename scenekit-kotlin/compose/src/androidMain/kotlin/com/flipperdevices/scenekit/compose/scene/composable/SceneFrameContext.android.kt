package com.flipperdevices.scenekit.compose.scene.composable

import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Choreographer
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MonotonicFrameClock
import androidx.compose.runtime.PausableMonotonicFrameClock
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import com.flipperdevices.scenekit.core.scene.renderLooper
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.android.asCoroutineDispatcher
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.suspendCancellableCoroutine

private const val LOG_TAG = "SceneKit"

@Composable
internal actual fun rememberSceneFrameContext(scene: SceneKitScene): CoroutineContext {
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val frameClock = remember(scene, lifecycle) {
        PausableMonotonicFrameClock(LooperFrameClock).apply { pause() }
    }
    LaunchedEffect(frameClock, lifecycle) {
        lifecycle.currentStateFlow
            .map { state -> state.isAtLeast(Lifecycle.State.STARTED) }
            .distinctUntilChanged()
            .collect { isStarted -> if (isStarted) frameClock.resume() else frameClock.pause() }
    }
    return remember(frameClock) { frameClock + Handler(scene.renderLooper).asCoroutineDispatcher().immediate }
}

private object LooperFrameClock : MonotonicFrameClock {
    override suspend fun <R> withFrameNanos(onFrame: (frameTimeNanos: Long) -> R): R {
        return suspendCancellableCoroutine { continuation ->
            val choreographer = Choreographer.getInstance()
            val callback = Choreographer.FrameCallback { frameTimeNanos ->
                continuation.resumeWith(runCatching { onFrame(frameTimeNanos) })
            }
            choreographer.postFrameCallback(callback)
            continuation.invokeOnCancellation { choreographer.removeFrameCallback(callback) }
        }
    }
}

@Composable
internal actual fun rememberDisplayRefreshRates(): Flow<Float> {
    val view = LocalView.current
    return remember(view) { observeDisplayRefreshRate(view) }
}

private fun observeDisplayRefreshRate(view: View): Flow<Float> = callbackFlow {
    val displayManager = view.context.getSystemService(DisplayManager::class.java)
    if (displayManager == null) {
        close()
        return@callbackFlow
    }
    val listener = object : DisplayManager.DisplayListener {
        override fun onDisplayAdded(displayId: Int) = Unit

        override fun onDisplayRemoved(displayId: Int) = Unit

        override fun onDisplayChanged(displayId: Int) {
            val display = view.display ?: return
            if (display.displayId == displayId) trySend(display.refreshRate)
        }
    }
    view.display?.let { display -> trySend(display.refreshRate) }
    displayManager.registerDisplayListener(listener, Handler(Looper.getMainLooper()))
    awaitClose { displayManager.unregisterDisplayListener(listener) }
}
    .distinctUntilChanged()
    .onEach { refreshRate -> Log.i(LOG_TAG, "display refresh rate ${refreshRate}Hz from Display.getRefreshRate") }
