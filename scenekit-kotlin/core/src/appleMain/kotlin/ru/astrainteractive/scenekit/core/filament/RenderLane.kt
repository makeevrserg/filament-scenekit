package ru.astrainteractive.scenekit.core.filament

internal class RenderLane(private val thread: LaneThread) {
    fun post(block: () -> Unit) {
        thread.post(block)
    }
}
