package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine

internal actual class EngineOutputRetirer actual constructor(
    engine: Engine,
    lane: RenderLane,
) : AutoCloseable {
    val queue: RetiringOutputQueue = RetiringOutputQueue(engine, lane)

    actual override fun close() {
        queue.finishBlocking()
    }
}
