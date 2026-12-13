package ru.astrainteractive.scenekit.core.log.logger

import android.util.Log
import ru.astrainteractive.scenekit.core.log.api.SceneLogger

public actual class PlatformSceneLogger actual constructor() : SceneLogger {
    actual override fun info(tag: String, message: String) {
        Log.i(tag, message)
    }

    actual override fun warn(
        tag: String,
        message: String,
        t: Throwable?,
    ) {
        if (t != null) Log.w(tag, message, t) else Log.w(tag, message)
    }

    actual override fun error(
        tag: String,
        message: String,
        t: Throwable?,
    ) {
        if (t != null) Log.e(tag, message, t) else Log.e(tag, message)
    }
}
