package ru.astrainteractive.scenekit.core.filament

import android.os.Handler
import android.os.HandlerThread
import android.os.Looper
import java.util.concurrent.Executor
import java.util.concurrent.RejectedExecutionException

internal actual class LaneThread actual constructor(name: String) : Executor, AutoCloseable {
    private val thread = HandlerThread(name).apply { start() }
    val looper: Looper = thread.looper
    private val handler = Handler(looper)

    actual override fun execute(command: Runnable) {
        if (!handler.post(command)) throw RejectedExecutionException("${thread.name} has quit")
    }

    actual override fun close() {
        thread.quitSafely()
    }
}
