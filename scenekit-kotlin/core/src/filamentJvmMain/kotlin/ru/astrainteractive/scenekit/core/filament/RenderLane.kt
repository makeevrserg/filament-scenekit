package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import java.util.concurrent.RejectedExecutionException

internal class RenderLane(val thread: LaneThread) : AutoCloseable {
    val dispatcher: CoroutineDispatcher = thread.asCoroutineDispatcher()
    val laneScope: CoroutineScope = CoroutineScope(SupervisorJob() + dispatcher)

    fun post(task: Runnable) {
        try {
            thread.execute(task)
        } catch (_: RejectedExecutionException) {
            return
        }
    }

    override fun close() {
        laneScope.cancel()
        thread.close()
    }

    init {
        laneScope.launch { raiseRenderThreadPriority() }
    }
}
