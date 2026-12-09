package com.flipperdevices.scenekit.core.runtime

import android.os.Process

internal actual fun raiseRenderThreadPriority() {
    Process.setThreadPriority(Process.THREAD_PRIORITY_DISPLAY)
}
