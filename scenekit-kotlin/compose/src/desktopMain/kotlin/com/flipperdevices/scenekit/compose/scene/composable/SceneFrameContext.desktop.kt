package com.flipperdevices.scenekit.compose.scene.composable

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.awt.LocalAwtWindow
import com.flipperdevices.scenekit.core.scene.SceneKitScene
import java.awt.DisplayMode
import java.awt.Window
import java.beans.PropertyChangeListener
import kotlin.coroutines.CoroutineContext
import kotlin.coroutines.EmptyCoroutineContext
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emptyFlow

private const val GRAPHICS_CONFIGURATION = "graphicsConfiguration"

@Composable
internal actual fun rememberSceneFrameContext(scene: SceneKitScene): CoroutineContext = EmptyCoroutineContext

@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal actual fun rememberDisplayRefreshRates(): Flow<Float> {
    val window = LocalAwtWindow.current
    return remember(window) { window?.let(::observeDisplayRefreshRate) ?: emptyFlow() }
}

private fun observeDisplayRefreshRate(window: Window): Flow<Float> = callbackFlow {
    val listener = PropertyChangeListener { trySend(readRefreshRate(window)) }
    trySend(readRefreshRate(window))
    window.addPropertyChangeListener(GRAPHICS_CONFIGURATION, listener)
    awaitClose { window.removePropertyChangeListener(GRAPHICS_CONFIGURATION, listener) }
}.distinctUntilChanged()

private fun readRefreshRate(window: Window): Float {
    val refreshRate = window.graphicsConfiguration?.device?.displayMode?.refreshRate ?: DisplayMode.REFRESH_RATE_UNKNOWN
    return refreshRate.toFloat()
}
