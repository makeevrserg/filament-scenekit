package ru.astrainteractive.scenekit.core.filament

import android.os.Process

internal actual fun raiseRenderThreadPriority() {
    Process.setThreadPriority(Process.THREAD_PRIORITY_DISPLAY)
}
