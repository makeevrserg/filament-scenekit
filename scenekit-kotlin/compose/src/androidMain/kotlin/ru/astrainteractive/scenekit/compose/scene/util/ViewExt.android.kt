package ru.astrainteractive.scenekit.compose.scene.util

import android.hardware.display.DisplayManager
import android.os.Handler
import android.os.Looper
import android.view.View
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.distinctUntilChanged

internal fun View.asDisplayRefreshRateFlow(): Flow<Float> {
    return callbackFlow {
        val displayManager = context.getSystemService(DisplayManager::class.java)
        if (displayManager == null) {
            close()
            return@callbackFlow
        }
        val listener = object : DisplayManager.DisplayListener {
            override fun onDisplayAdded(displayId: Int) = Unit

            override fun onDisplayRemoved(displayId: Int) = Unit

            override fun onDisplayChanged(displayId: Int) {
                val display = display ?: return
                if (display.displayId == displayId) trySend(display.refreshRate)
            }
        }
        display?.let { current -> trySend(current.refreshRate) }
        displayManager.registerDisplayListener(listener, Handler(Looper.getMainLooper()))
        awaitClose { displayManager.unregisterDisplayListener(listener) }
    }.distinctUntilChanged()
}
