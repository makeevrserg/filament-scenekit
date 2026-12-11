package com.flipperdevices.scenekit.core.runtime

import java.util.concurrent.RejectedExecutionException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

internal class RenderLane(name: String) : AutoCloseable {
    val thread = LaneThread(name)

    val dispatcher: CoroutineDispatcher = thread.asCoroutineDispatcher()
    val laneScope: CoroutineScope = CoroutineScope(SupervisorJob() + dispatcher)

    init {
        laneScope.launch { raiseRenderThreadPriority() }
    }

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
}
