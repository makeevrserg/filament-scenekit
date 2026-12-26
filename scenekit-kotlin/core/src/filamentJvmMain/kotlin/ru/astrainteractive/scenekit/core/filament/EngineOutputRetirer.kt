package ru.astrainteractive.scenekit.core.filament

import com.google.android.filament.Engine

internal expect class EngineOutputRetirer(
    engine: Engine,
    lane: RenderLane,
) : AutoCloseable {
    override fun close()
}
