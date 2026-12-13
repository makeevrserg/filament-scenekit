package ru.astrainteractive.scenekit.core.filament

import java.util.concurrent.Executor
import java.util.concurrent.Executors

internal actual class LaneThread actual constructor(name: String) : Executor, AutoCloseable {
    private val executor = Executors.newSingleThreadExecutor { task ->
        Thread(task, name).apply { isDaemon = true }
    }

    actual override fun execute(command: Runnable) {
        executor.execute(command)
    }

    actual override fun close() {
        executor.shutdownNow()
    }
}
