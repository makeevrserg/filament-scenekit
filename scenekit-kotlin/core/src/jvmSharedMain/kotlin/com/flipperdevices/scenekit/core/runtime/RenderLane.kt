package com.flipperdevices.scenekit.core.runtime

import java.util.concurrent.Executors
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExecutorCoroutineDispatcher
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

internal class RenderLane(name: String) : AutoCloseable {
    private val executor = Executors.newSingleThreadExecutor { task -> Thread(task, name).apply { isDaemon = true } }
    private val sceneCountState = MutableStateFlow(0)

    val dispatcher: ExecutorCoroutineDispatcher = executor.asCoroutineDispatcher()
    val laneScope: CoroutineScope = CoroutineScope(SupervisorJob() + dispatcher)
    val sceneCount: StateFlow<Int> = sceneCountState.asStateFlow()

    init {
        laneScope.launch { raiseRenderThreadPriority() }
    }

    fun retain() {
        sceneCountState.update { count -> count + 1 }
    }

    fun release() {
        sceneCountState.update { count -> (count - 1).coerceAtLeast(0) }
    }

    override fun close() {
        laneScope.cancel()
        dispatcher.close()
    }
}
