package ru.astrainteractive.scenekit.compose.scene.util

import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import java.awt.DisplayMode
import java.awt.Window
import java.beans.PropertyChangeListener

private const val GRAPHICS_CONFIGURATION = "graphicsConfiguration"

private fun Window.readDisplayRefreshRate(): Float {
    val refreshRate = graphicsConfiguration?.device?.displayMode?.refreshRate ?: DisplayMode.REFRESH_RATE_UNKNOWN
    return refreshRate.toFloat()
}

internal fun Window.asDisplayRefreshRateFlow(): Flow<Float> {
    return callbackFlow {
        val listener = PropertyChangeListener { trySend(readDisplayRefreshRate()) }
        trySend(readDisplayRefreshRate())
        addPropertyChangeListener(GRAPHICS_CONFIGURATION, listener)
        awaitClose { removePropertyChangeListener(GRAPHICS_CONFIGURATION, listener) }
    }.distinctUntilChanged()
}
