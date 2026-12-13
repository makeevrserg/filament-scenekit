package ru.astrainteractive.scenekit.core.filament

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

internal class SceneLaneExecutor(val lane: RenderLane) {
    private val failureState = MutableStateFlow<Throwable?>(null)
    private val closed = MutableStateFlow(false)

    val failure: StateFlow<Throwable?> = failureState.asStateFlow()
    val isClosed: StateFlow<Boolean> = closed.asStateFlow()

    fun fail(t: Throwable) {
        failureState.value = t
    }

    fun runOnLane(block: () -> Unit) {
        lane.laneScope.launch {
            if (closed.value || failureState.value != null) return@launch
            try {
                block.invoke()
            } catch (t: CancellationException) {
                throw t
            } catch (t: Throwable) {
                fail(t)
            }
        }
    }

    fun runOnLaneAfterLoad(loading: Job, block: () -> Unit) {
        lane.laneScope.launch {
            loading.join()
            if (closed.value || failureState.value != null) return@launch
            try {
                block.invoke()
            } catch (t: CancellationException) {
                throw t
            } catch (t: Throwable) {
                fail(t)
            }
        }
    }

    fun runOnLaneEvenClosed(block: () -> Unit): Job {
        return lane.laneScope.launch {
            try {
                block.invoke()
            } catch (t: CancellationException) {
                throw t
            } catch (t: Throwable) {
                fail(t)
            }
        }
    }

    fun markClosed(): Boolean {
        if (closed.value) return false
        closed.value = true
        return true
    }
}
