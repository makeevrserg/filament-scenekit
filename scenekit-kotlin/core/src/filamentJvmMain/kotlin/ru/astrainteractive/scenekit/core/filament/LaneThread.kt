package ru.astrainteractive.scenekit.core.filament

import java.util.concurrent.Executor

internal expect class LaneThread(name: String) : Executor, AutoCloseable {
    override fun execute(command: Runnable)

    override fun close()
}
